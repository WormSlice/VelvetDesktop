param(
    [switch]$CoreOnly,
    [switch]$UiOnly,
    [switch]$Build
)

$baseDir = if ($PSScriptRoot) { $PSScriptRoot } else { "D:\MyLileWallpaper" }
$coreExe = Join-Path $baseDir "src\Lively\Lively\bin\x64\Debug\net9.0-windows10.0.18362.0\Lively.exe"
$uiExe = Join-Path $baseDir "src\Lively\Lively.UI.WinUI\bin\x64\Debug\net9.0-windows10.0.22621.0\Lively.UI.WinUI.exe"

# Detener instancias según el modo solicitado
if ($UiOnly) {
    Get-Process -Name "Lively.UI.WinUI" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
} else {
    # Primero la app principal: el Watchdog detecta su cierre y restaura la barra de tareas/area de trabajo.
    $names = if ($CoreOnly) { @("Lively") } else { @("Lively", "Lively.UI.WinUI", "Velvet Desktop*") }
    Get-Process -Name $names -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    $watchdog = Get-Process -Name "Lively.Watchdog" -ErrorAction SilentlyContinue
    if ($watchdog) { $watchdog | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue }
    Get-Process -Name "Lively.Watchdog" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Milliseconds 600

$needsBuild = $Build -or (-not (Test-Path $coreExe)) -or (-not (Test-Path $uiExe))
if (-not $needsBuild) {
    $latestSrc = Get-ChildItem -Path (Join-Path $baseDir "src\Lively") -Recurse -Include *.cs, *.xaml, *.js, *.css -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($latestSrc -and $latestSrc.LastWriteTime -gt (Get-Item $coreExe).LastWriteTime) {
        $needsBuild = $true
    }
}

if ($needsBuild) {
    Write-Host "Detectados cambios en el código fuente. Compilando Velvet Desktop antes de iniciar..." -ForegroundColor Yellow
    & (Join-Path $baseDir "build.ps1")
}

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public class ProcessLauncher {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct STARTUPINFO {
        public int cb;
        public string lpReserved;
        public string lpDesktop;
        public string lpTitle;
        public int dwX;
        public int dwY;
        public int dwXSize;
        public int dwYSize;
        public int dwXCountChars;
        public int dwYCountChars;
        public int dwFillAttribute;
        public int dwFlags;
        public short wShowWindow;
        public short cbReserved2;
        public IntPtr lpReserved2;
        public IntPtr hStdInput;
        public IntPtr hStdOutput;
        public IntPtr hStdError;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct PROCESS_INFORMATION {
        public IntPtr hProcess;
        public IntPtr hThread;
        public int dwProcessId;
        public int dwThreadId;
    }

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern bool CreateProcess(
        string lpApplicationName,
        string lpCommandLine,
        IntPtr lpProcessAttributes,
        IntPtr lpThreadAttributes,
        bool bInheritHandles,
        uint dwCreationFlags,
        IntPtr lpEnvironment,
        string lpCurrentDirectory,
        ref STARTUPINFO lpStartupInfo,
        out PROCESS_INFORMATION lpProcessInformation
    );

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool CloseHandle(IntPtr hObject);

    public static int StartOnDefaultDesktop(string exePath, string args, string workingDir) {
        STARTUPINFO si = new STARTUPINFO();
        si.cb = Marshal.SizeOf(si);
        si.lpDesktop = @"WinSta0\Default";
        PROCESS_INFORMATION pi = new PROCESS_INFORMATION();
        string cmd = "\"" + exePath + "\" " + (args ?? "");
        bool ok = CreateProcess(null, cmd, IntPtr.Zero, IntPtr.Zero, false, 0, IntPtr.Zero, workingDir, ref si, out pi);
        if (!ok) {
            int err = Marshal.GetLastWin32Error();
            throw new Exception("CreateProcess failed with error " + err);
        }
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
        return pi.dwProcessId;
    }
}
"@ -ErrorAction SilentlyContinue

function Start-AppDesktop($exe, $args) {
    try {
        $pidNum = [ProcessLauncher]::StartOnDefaultDesktop($exe, $args, (Split-Path $exe))
        Write-Host "Iniciado con exito en WinSta0\Default (PID: $pidNum): $exe" -ForegroundColor Green
        return $pidNum
    } catch {
        Write-Warning "Fallo al iniciar en WinSta0\Default: $_. Fallback a Start-Process..."
        $proc = Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory (Split-Path $exe) -PassThru
        return $proc.Id
    }
}

$corePid = $null
if ($UiOnly) {
    Write-Host "Iniciando Velvet Desktop UI..." -ForegroundColor Cyan
    Start-AppDesktop $uiExe ""
} elseif ($CoreOnly) {
    Write-Host "Iniciando Velvet Desktop Core..." -ForegroundColor Cyan
    $corePid = Start-AppDesktop $coreExe ""
} else {
    Write-Host "Iniciando Velvet Desktop Core (servicio en segundo plano)..." -ForegroundColor Cyan
    $corePid = Start-AppDesktop $coreExe ""
    
    Start-Sleep -Seconds 2
    
    Write-Host "Iniciando Velvet Desktop UI (interfaz gráfica)..." -ForegroundColor Cyan
    Start-AppDesktop $uiExe ""
}

Write-Host "`n[OK] Velvet Desktop iniciado correctamente en el escritorio interactivo." -ForegroundColor Green

if ($corePid) {
    Wait-Process -Id $corePid
}

