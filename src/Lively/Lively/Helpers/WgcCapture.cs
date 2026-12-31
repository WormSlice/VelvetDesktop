using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using Windows.Graphics.Capture;
using Windows.Graphics.DirectX;
using Windows.Graphics.DirectX.Direct3D11;

namespace Lively.Helpers
{
    /// <summary>
    /// Live copy of one window through Windows.Graphics.Capture: the GPU hands over a frame each time the window's
    /// content changes, at the content's own rate (a 60 fps video gives 60 frames, a still desktop none), without
    /// stalling it the way PrintWindow does. Only the part someone asked for (<see cref="Want"/>) is read back.
    /// It reads the window itself, so Velvet Desktop's own windows on top are never in the frames.
    /// </summary>
    internal sealed class WgcCapture : IDisposable
    {
        private static readonly object gpu = new(); // the immediate context is not thread-safe
        private static IntPtr device, context;
        private static IDirect3DDevice winrtDevice;
        private static bool? supported;

        /// <summary>Raised on a capture thread when any window has a new frame.</summary>
        public static event Action FrameArrived;

        private readonly IntPtr hwnd;
        private readonly GraphicsCaptureItem item;
        private readonly Direct3D11CaptureFramePool pool;
        private readonly GraphicsCaptureSession session;
        private Windows.Graphics.SizeInt32 size;
        private IntPtr staging, last;
        private int stagingW, stagingH, lastW, lastH;
        private Rectangle window;
        private long lastCopy;
        private readonly List<(Rectangle rect, long at)> wanted = new();

        /// <summary>The latest copy (of the wanted part) and where it is on screen, physical pixels.</summary>
        public Bitmap Frame { get; private set; }
        public Rectangle FrameRect { get; private set; }
        public long LastUsed { get; set; } = Environment.TickCount64;
        public readonly object Sync = new();

        private WgcCapture(IntPtr hwnd)
        {
            this.hwnd = hwnd;
            item = CreateItem(hwnd);
            size = item.Size;
            pool = Direct3D11CaptureFramePool.CreateFreeThreaded(winrtDevice, DirectXPixelFormat.B8G8R8A8UIntNormalized, 2, size);
            pool.FrameArrived += OnFrame;
            session = pool.CreateCaptureSession(item);
            SetBool(session, IID_ISession3, 7, false); // IsBorderRequired = false: no yellow frame around the window
            SetBool(session, IID_ISession2, 7, false); // IsCursorCaptureEnabled = false
            session.StartCapture();
        }

        /// <summary>A capture of the window, or null where Windows.Graphics.Capture cannot read it.</summary>
        public static WgcCapture TryCreate(IntPtr hwnd)
        {
            if (!EnsureDevice())
                return null;
            try { return new WgcCapture(hwnd); }
            catch { return null; }
        }

        /// <summary>
        /// Asks for this screen area (physical pixels) to be in the frames. A window that is not changing sends no
        /// new frame: an area outside the last copy is read at once from the frame kept on the GPU.
        /// </summary>
        public void Want(Rectangle screen)
        {
            bool covered;
            lock (Sync)
            {
                long now = LastUsed = Environment.TickCount64;
                wanted.RemoveAll(w => now - w.at > 600);
                wanted.Add((screen, now));
                var have = FrameRect;
                var need = Rectangle.Intersect(screen, window);
                covered = Frame != null && (need.IsEmpty || have.Contains(need));
            }
            if (!covered)
                ReadWanted();
        }

        private unsafe void OnFrame(Direct3D11CaptureFramePool sender, object args)
        {
            using var frame = sender.TryGetNextFrame();
            if (frame == null)
                return;
            // At most ~60 copies a second: a game at 144-240 fps would otherwise cost a copy per frame for nothing
            // the glass can show.
            long now = Environment.TickCount64;
            if (now - lastCopy < 15)
                return;
            lastCopy = now;
            try
            {
                if (frame.ContentSize.Width != size.Width || frame.ContentSize.Height != size.Height)
                {
                    size = frame.ContentSize;
                    pool.Recreate(winrtDevice, DirectXPixelFormat.B8G8R8A8UIntNormalized, 2, size);
                    return;
                }
                // Where the frame sits on screen: the window's visible bounds (without the invisible resize border).
                if (DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, out RECT b, Marshal.SizeOf<RECT>()) != 0 && !GetWindowRect(hwnd, out b))
                    return;
                var tex = Texture(frame.Surface);
                try
                {
                    lock (gpu)
                    {
                        if (last == IntPtr.Zero || lastW != size.Width || lastH != size.Height)
                        {
                            if (last != IntPtr.Zero) Marshal.Release(last);
                            last = CreateTexture(size.Width, size.Height, 0 /* DEFAULT */, 0);
                            lastW = size.Width; lastH = size.Height;
                        }
                        if (last == IntPtr.Zero)
                            return;
                        var copyAll = (delegate* unmanaged[Stdcall]<IntPtr, IntPtr, IntPtr, void>)VTable(context, 47);
                        copyAll(context, last, tex);
                    }
                }
                finally { Marshal.Release(tex); }
                lock (Sync)
                    window = new Rectangle(b.L, b.T, Math.Min(size.Width, b.R - b.L), Math.Min(size.Height, b.B - b.T));
                if (ReadWanted())
                    FrameArrived?.Invoke();
            }
            catch { /* the window closed or resized mid-frame */ }
        }

        /// <summary>Copies the wanted part of the kept frame into <see cref="Frame"/>.</summary>
        private bool ReadWanted()
        {
            Rectangle roi, win;
            lock (Sync)
            {
                long now = Environment.TickCount64;
                wanted.RemoveAll(w => now - w.at > 600);
                if (wanted.Count == 0 || window.IsEmpty)
                    return false;
                roi = wanted[0].rect;
                foreach (var w in wanted) roi = Rectangle.Union(roi, w.rect);
                win = window;
            }
            roi.Intersect(win);
            if (roi.Width < 1 || roi.Height < 1)
                return false;
            var bmp = Read(roi.X - win.X, roi.Y - win.Y, roi.Width, roi.Height);
            if (bmp == null)
                return false;
            Bitmap old;
            lock (Sync)
            {
                old = Frame;
                Frame = bmp;
                FrameRect = roi;
            }
            old?.Dispose();
            return true;
        }

        private static IntPtr Texture(IDirect3DSurface surface)
        {
            var access = WinRT.CastExtensions.As<IDirect3DDxgiInterfaceAccess>(surface);
            var iid = IID_Texture2D;
            return access.GetInterface(ref iid);
        }

        private static unsafe IntPtr CreateTexture(int w, int h, uint usage, uint cpu)
        {
            var desc = new D3D11_TEXTURE2D_DESC
            {
                Width = (uint)w, Height = (uint)h, MipLevels = 1, ArraySize = 1, Format = 87 /* B8G8R8A8_UNORM */,
                SampleCount = 1, Usage = usage, CPUAccessFlags = cpu
            };
            IntPtr t;
            var create = (delegate* unmanaged[Stdcall]<IntPtr, D3D11_TEXTURE2D_DESC*, IntPtr, IntPtr*, int>)VTable(device, 5);
            return create(device, &desc, IntPtr.Zero, &t) < 0 ? IntPtr.Zero : t;
        }

        private unsafe Bitmap Read(int x, int y, int w, int h)
        {
            lock (gpu)
            {
                if (last == IntPtr.Zero)
                    return null;
                if (staging == IntPtr.Zero || stagingW != w || stagingH != h)
                {
                    if (staging != IntPtr.Zero) Marshal.Release(staging);
                    staging = CreateTexture(w, h, 3 /* STAGING */, 0x20000 /* CPU READ */);
                    stagingW = w; stagingH = h;
                    if (staging == IntPtr.Zero)
                        return null;
                }
                var box = new D3D11_BOX { left = (uint)x, top = (uint)y, front = 0, right = (uint)(x + w), bottom = (uint)(y + h), back = 1 };
                var copy = (delegate* unmanaged[Stdcall]<IntPtr, IntPtr, uint, uint, uint, uint, IntPtr, uint, D3D11_BOX*, void>)VTable(context, 46);
                copy(context, staging, 0, 0, 0, 0, last, 0, &box);
                D3D11_MAPPED_SUBRESOURCE map;
                var mapFn = (delegate* unmanaged[Stdcall]<IntPtr, IntPtr, uint, int, uint, D3D11_MAPPED_SUBRESOURCE*, int>)VTable(context, 14);
                if (mapFn(context, staging, 0, 1 /* READ */, 0, &map) < 0)
                    return null;
                var bmp = new Bitmap(w, h, PixelFormat.Format32bppRgb);
                var data = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.WriteOnly, PixelFormat.Format32bppRgb);
                for (int row = 0; row < h; row++)
                    Buffer.MemoryCopy((byte*)map.pData + row * map.RowPitch, (byte*)data.Scan0 + row * data.Stride, data.Stride, w * 4);
                bmp.UnlockBits(data);
                var unmap = (delegate* unmanaged[Stdcall]<IntPtr, IntPtr, uint, void>)VTable(context, 15);
                unmap(context, staging, 0);
                return bmp;
            }
        }

        public void Dispose()
        {
            try { session?.Dispose(); } catch { }
            try { pool?.Dispose(); } catch { }
            lock (gpu)
            {
                if (staging != IntPtr.Zero) Marshal.Release(staging);
                if (last != IntPtr.Zero) Marshal.Release(last);
                staging = last = IntPtr.Zero;
            }
            lock (Sync)
            {
                Frame?.Dispose();
                Frame = null;
            }
        }

        private static bool EnsureDevice()
        {
            if (supported.HasValue)
                return supported.Value;
            try
            {
                // Borderless capture (Windows 11) is required: a yellow frame around the desktop is not acceptable.
                if (!GraphicsCaptureSession.IsSupported() || !Windows.Foundation.Metadata.ApiInformation.IsPropertyPresent("Windows.Graphics.Capture.GraphicsCaptureSession", "IsBorderRequired"))
                    return (supported = false).Value;
                if (D3D11CreateDevice(IntPtr.Zero, 1 /* HARDWARE */, IntPtr.Zero, 0x20 /* BGRA */, IntPtr.Zero, 0, 7, out device, out _, out context) < 0)
                    return (supported = false).Value;
                var iid = IID_DXGIDevice;
                Marshal.QueryInterface(device, ref iid, out IntPtr dxgi);
                CreateDirect3D11DeviceFromDXGIDevice(dxgi, out IntPtr inspectable);
                Marshal.Release(dxgi);
                winrtDevice = WinRT.MarshalInterface<IDirect3DDevice>.FromAbi(inspectable);
                Marshal.Release(inspectable);
                supported = true;
            }
            catch
            {
                supported = false;
            }
            return supported.Value;
        }

        private static GraphicsCaptureItem CreateItem(IntPtr hwnd)
        {
            var factory = WinRT.ActivationFactory.Get("Windows.Graphics.Capture.GraphicsCaptureItem");
            var interop = factory.AsInterface<IGraphicsCaptureItemInterop>();
            var iid = IID_GraphicsCaptureItem;
            IntPtr ptr = interop.CreateForWindow(hwnd, ref iid);
            try { return GraphicsCaptureItem.FromAbi(ptr); }
            finally { Marshal.Release(ptr); }
        }

        /// <summary>Sets a boolean property through its WinRT interface (not in this SDK's projection).</summary>
        private static unsafe void SetBool(object winrtObject, Guid iid, int slot, bool value)
        {
            try
            {
                var unk = ((WinRT.IWinRTObject)winrtObject).NativeObject.ThisPtr;
                if (Marshal.QueryInterface(unk, ref iid, out IntPtr p) < 0)
                    return;
                var set = (delegate* unmanaged[Stdcall]<IntPtr, byte, int>)VTable(p, slot);
                set(p, value ? (byte)1 : (byte)0);
                Marshal.Release(p);
            }
            catch { }
        }

        private static unsafe IntPtr VTable(IntPtr obj, int slot) => (*(IntPtr**)obj)[slot];

        // After IInspectable's 6 slots: IGraphicsCaptureSession2 { get/put_IsCursorCaptureEnabled (6, 7) }, IGraphicsCaptureSession3 { get/put_IsBorderRequired (6, 7) }
        private static readonly Guid IID_ISession2 = new("2c39ae40-7d2e-5044-804e-8b6799d4cf9e");
        private static readonly Guid IID_ISession3 = new("f2cdd966-22ae-5ea1-9596-3a289344c3be");
        private static readonly Guid IID_GraphicsCaptureItem = new("79C3F95B-31F7-4EC2-A464-632EF5D30760");
        private static readonly Guid IID_Texture2D = new("6f15aaf2-d208-4e89-9ab4-489535d34f9c");
        private static readonly Guid IID_DXGIDevice = new("54ec77fa-1377-44e6-8c32-88fd5f44c84c");

        [ComImport, Guid("3628E81B-3CAC-4C60-B7F4-23CE0E0C3356"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IGraphicsCaptureItemInterop
        {
            IntPtr CreateForWindow([In] IntPtr window, [In] ref Guid iid);
            IntPtr CreateForMonitor([In] IntPtr monitor, [In] ref Guid iid);
        }

        [ComImport, Guid("A9B3D012-3DF2-4EE3-B8D1-8695F457D3C1"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IDirect3DDxgiInterfaceAccess
        {
            IntPtr GetInterface([In] ref Guid iid);
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct D3D11_TEXTURE2D_DESC
        {
            public uint Width, Height, MipLevels, ArraySize, Format, SampleCount, SampleQuality, Usage, BindFlags, CPUAccessFlags, MiscFlags;
        }

        [StructLayout(LayoutKind.Sequential)] private struct D3D11_BOX { public uint left, top, front, right, bottom, back; }
        [StructLayout(LayoutKind.Sequential)] private unsafe struct D3D11_MAPPED_SUBRESOURCE { public void* pData; public uint RowPitch, DepthPitch; }
        [StructLayout(LayoutKind.Sequential)] private struct RECT { public int L, T, R, B; }

        private const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
        [DllImport("dwmapi.dll")] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT value, int size);
        [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
        [DllImport("d3d11.dll")]
        private static extern int D3D11CreateDevice(IntPtr adapter, int driverType, IntPtr software, uint flags, IntPtr levels, uint numLevels, uint sdk, out IntPtr device, out int level, out IntPtr context);
        [DllImport("d3d11.dll")] private static extern int CreateDirect3D11DeviceFromDXGIDevice(IntPtr dxgiDevice, out IntPtr graphicsDevice);
    }
}
