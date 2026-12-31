'use strict';

// Shared Liquid Glass (Control Center, menu bar, Dock, taskbar mod, desktop widgets...).
// Recipe: the liquid glass template (oval lens displacement map + chromatic aberration) built per element size,
// with a light frost inside the filter. Only Chromium (WebView2) supports SVG filters in backdrop-filter.
//
// Two ways to feed the lens:
//   LiquidGlass.attach(el)                      the element's own backdrop-filter bends what the page paints behind
//                                               it (pages that paint a capture of the screen behind them).
//   LiquidGlass.attach(el, { wallpaper: true }) for windows over the desktop with nothing painted behind: a slice
//                                               of the wallpaper (LiquidGlass.setWallpaper) goes under the glass.
//   LiquidGlass.attach(el, { lensOnly: true })  only keeps --lg (the lens) up to date; the page styles the glass.
(function () {
    const svgNs = 'http://www.w3.org/2000/svg';
    let defs = null;
    const made = new Set();
    const tracked = new Map(); // element -> { wallpaper, glass, under }
    let wall = null;

    function ensureDefs() {
        if (defs) return;
        defs = document.createElementNS(svgNs, 'svg');
        defs.setAttribute('width', '0');
        defs.setAttribute('height', '0');
        defs.setAttribute('aria-hidden', 'true');
        defs.style.position = 'absolute';
        document.body.append(defs);
    }

    // Red/green gradients push every point toward the centre (strongest at the rim); a blurred neutral-grey
    // inner shape keeps the middle undistorted. Sized to the element so the lens follows its rounded shape.
    function displacementMap(w, h, r) {
        const inset = Math.max(4, Math.round(Math.min(w, h) * 0.036));
        const innerBlur = Math.max(4, Math.round(Math.min(w, h) * 0.036));
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">` +
            `<defs><linearGradient id="Y" x1="0" x2="0" y1="7%" y2="93%"><stop offset="0%" stop-color="#0F0"/><stop offset="100%" stop-color="#000"/></linearGradient>` +
            `<linearGradient id="X" x1="5%" x2="95%" y1="0" y2="0"><stop offset="0%" stop-color="#F00"/><stop offset="100%" stop-color="#000"/></linearGradient></defs>` +
            `<rect width="${w}" height="${h}" fill="#808080"/><g filter="blur(2px)">` +
            `<rect width="${w}" height="${h}" fill="#000080"/>` +
            `<rect width="${w}" height="${h}" fill="url(#Y)" style="mix-blend-mode:screen"/>` +
            `<rect width="${w}" height="${h}" fill="url(#X)" style="mix-blend-mode:screen"/>` +
            `<rect x="${inset}" y="${inset}" width="${w - inset * 2}" height="${h - inset * 2}" rx="${Math.max(0, r - inset)}" ry="${Math.max(0, r - inset)}" fill="#808080" filter="blur(${innerBlur}px)"/>` +
            `</g></svg>`;
        // The template uses 166 for a 420x280 oval: scale with the shorter side, capped so big sheets (Start menu)
        // bend only their rim instead of swirling a wide band.
        return { url: 'data:image/svg+xml;utf8,' + encodeURIComponent(svg), scale: Math.min(166, 166 * Math.min(w, h) / 280) };
    }

    // Pieces that morph (the Dynamic Island) pass through many sizes: keep the newest filters, drop the oldest ones
    // nothing uses any more, so a long session does not pile up thousands of them.
    const MAX_FILTERS = 48;
    function pruneFilters() {
        if (made.size <= MAX_FILTERS) return;
        const inUse = new Set([...tracked.values()].map(t => (t.glass.style.getPropertyValue('--lg').match(/#([^)]+)\)/) || [])[1]));
        for (const old of made) {
            if (made.size <= MAX_FILTERS) break;
            if (inUse.has(old)) continue;
            made.delete(old);
            defs.querySelector(`#${CSS.escape(old)}`)?.remove();
        }
    }

    function filterFor(w, h, r, frostPx) {
        ensureDefs();
        const id = `lg-${w}-${h}-${Math.round(r)}${frostPx ? '-f' + frostPx : ''}`;
        if (made.has(id)) return id;
        made.add(id);
        pruneFilters();
        const el = (name, attrs) => {
            const n = document.createElementNS(svgNs, name);
            for (const k in attrs) n.setAttribute(k, attrs[k]);
            return n;
        };
        const map = displacementMap(w, h, r);
        const f = el('filter', { id, x: 0, y: 0, width: w, height: h, filterUnits: 'userSpaceOnUse', 'color-interpolation-filters': 'sRGB' });
        f.append(el('feImage', { href: map.url, x: 0, y: 0, width: w, height: h, result: 'map' }));
        // Frost inside the filter: Chromium drops CSS blur() listed next to an SVG backdrop filter.
        // The frost grows with the piece: 3 px reads as frosted on a Control Center tile, but a large sheet (Start
        // menu, menus) needs more or it looks like clear plastic. Same material, scaled.
        // opts.frost overrides it (Start menu Liquid Glass: the light Control Center frost on a big sheet).
        const frost = (frostPx || Math.min(10, Math.max(3, Math.sqrt(w * h) / 60))).toFixed(1);
        f.append(el('feGaussianBlur', { in: 'SourceGraphic', stdDeviation: frost, result: 'frost' }));
        // Chromatic aberration: red, green and blue bend by slightly different amounts, then recombine.
        const channels = [['dR', '1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0', 0],
                          ['dG', '0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0', 2],
                          ['dB', '0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0', 4]];
        for (const [name, matrix, less] of channels) {
            f.append(el('feDisplacementMap', { in: 'frost', in2: 'map', scale: Math.max(1, map.scale - less * map.scale / 166).toFixed(1), xChannelSelector: 'R', yChannelSelector: 'G' }));
            f.append(el('feColorMatrix', { type: 'matrix', values: matrix, result: name }));
        }
        f.append(el('feBlend', { in: 'dR', in2: 'dG', mode: 'screen', result: 'rg' }));
        f.append(el('feBlend', { in: 'rg', in2: 'dB', mode: 'screen' }));
        defs.append(f);
        return id;
    }

    function update(el) {
        const t = tracked.get(el);
        if (!t) return;
        const w = Math.round(el.offsetWidth), h = Math.round(el.offsetHeight);
        if (!w || !h) return;
        // While a piece changes size (the island's spring) it is frosted without the lens, which is rebuilt only
        // once it settles: a new lens every few pixels cost slower PCs most of their frames mid-animation.
        const moving = t.lastW !== undefined && (w !== t.lastW || h !== t.lastH);
        t.lastW = w; t.lastH = h;
        if (moving && !t.flat) { clearTimeout(t.settle); t.settle = setTimeout(() => update(el), 140); }
        if (t.flat || moving) {
            // Flat glass: frost without the lens, so pieces that touch read as one surface (no seams).
            t.glass.style.setProperty('--lg', 'blur(7px)');
        } else {
            // Sizes in 8 px steps: a piece that grows with a spring reuses lenses instead of building one per frame.
            const qw = Math.max(8, Math.round(w / 8) * 8), qh = Math.max(8, Math.round(h / 8) * 8);
            const r = Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, qw / 2, qh / 2);
            t.glass.style.setProperty('--lg', `url(#${filterFor(qw, qh, Math.round(r / 2) * 2, t.frost)})`);
        }
        if (t.under && wall) {
            // Line the wallpaper slice up with the real wallpaper behind the window.
            const rect = el.getBoundingClientRect();
            // Elements may be scaled (widgets): work in the element's own, unscaled pixels.
            const k = el.offsetWidth ? rect.width / el.offsetWidth : 1;
            t.under.style.backgroundPosition = `${(wall.x - rect.left) / k}px ${(wall.y - rect.top) / k}px`;
            t.under.style.backgroundSize = `${wall.w / k}px ${wall.h / k}px`;
        }
    }

    const resizer = new ResizeObserver(entries => entries.forEach(e => update(e.target)));

    function attach(el, opts) {
        if (!el || tracked.has(el)) return;
        const wallpaper = !!(opts && opts.wallpaper);
        let glass = el, under = null;
        if (wallpaper) {
            if (getComputedStyle(el).position === 'static') el.style.position = 'relative';
            el.classList.add('lg-host');
            under = document.createElement('div');
            under.className = 'lg-under';
            glass = document.createElement('div');
            glass.className = 'lg-glass';
            el.prepend(under, glass);
            if (wall && !liveRegions.length) applyWall(under);
            if (media) addCanvas(under);
        } else if (!(opts && opts.lensOnly)) {
            el.classList.add('lg-self');
        }
        tracked.set(el, { wallpaper, glass, under, frost: opts && opts.frost, flat: !!(opts && opts.flat) });
        resizer.observe(el);
        update(el);
    }

    function detach(el) {
        const t = tracked.get(el);
        if (!t) return;
        resizer.unobserve(el);
        tracked.delete(el);
        el.classList.remove('lg-host', 'lg-self');
        t.under?.remove();
        if (t.glass !== el) t.glass.remove();
        el.style.removeProperty('--lg');
    }

    function applyWall(under) {
        under.style.backgroundImage = `url("${wall.url}")`;
        under.style.backgroundSize = `${wall.w}px ${wall.h}px`;
    }

    // ---------- Moving wallpapers (video / GIF) ----------
    // One hidden copy of the wallpaper per page; every frame is drawn, cropped to each piece's place on screen,
    // into a canvas under that piece. The glass above refracts it, so it moves like the real wallpaper behind.
    let media = null, mediaUrl = null, frameTimer = 0;

    function addCanvas(under) {
        if (under.querySelector('canvas')) return;
        const c = document.createElement('canvas');
        c.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;border-radius:inherit';
        under.append(c);
    }

    let liveCanvas = null;

    // Live areas (desktop widgets): the host captures what is behind each glass element, area by area.
    let liveRegions = [];

    function setLiveRegions(items) {
        if (!items.length) {
            // Live glass switched off: back to the wallpaper (or its video), no frozen last frame.
            liveRegions = [];
            if (!media) for (const t of tracked.values()) t.under?.querySelector('canvas')?.remove();
            if (wall) for (const t of tracked.values()) if (t.under) applyWall(t.under);
            return;
        }
        // Live frames show what is really behind: the still wallpaper slice must not show through meanwhile.
        if (!liveRegions.length) for (const t of tracked.values()) if (t.under) t.under.style.backgroundImage = '';
        items.forEach((it, i) => {
            const reg = liveRegions[i] || (liveRegions[i] = { img: new Image() });
            Object.assign(reg, { x: it.x, y: it.y, w: it.w, h: it.h, lum: it.lum });
            reg.img.onload = drawRegions;
            reg.img.src = it.src;
        });
        liveRegions.length = items.length;
        for (const t of tracked.values()) if (t.under) addCanvas(t.under);
        if (!redrawing) { redrawing = true; requestAnimationFrame(redraw); }
    }

    // Pieces grow and move every frame (the island's spring): draw them from the latest capture at the screen's
    // frame rate, so the glass follows the animation instead of jumping at each new capture.
    let redrawing = false;
    function redraw() {
        if (!liveRegions.length) { redrawing = false; return; }
        drawRegions();
        requestAnimationFrame(redraw);
    }

    function drawRegions() {
        for (const [el, t] of tracked) {
            const c = t.under && t.under.querySelector('canvas');
            if (!c) continue;
            const r = el.getBoundingClientRect();
            // The capture that covers most of the piece (while a piece grows past the last capture, it keeps the
            // part it has instead of going blank until the next one arrives).
            let reg = null, best = 0;
            for (const g of liveRegions) {
                if (!g.img.naturalWidth) continue;
                const ow = Math.min(r.right, g.x + g.w) - Math.max(r.left, g.x), oh = Math.min(r.bottom, g.y + g.h) - Math.max(r.top, g.y);
                if (ow > 0 && oh > 0 && ow * oh > best) { best = ow * oh; reg = g; }
            }
            if (!reg) continue;
            const w = Math.max(1, Math.round(r.width)), h = Math.max(1, Math.round(r.height));
            if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
            const k = reg.img.naturalWidth / reg.w; // capture pixels per CSS px
            const x0 = Math.max(r.left, reg.x), y0 = Math.max(r.top, reg.y);
            const x1 = Math.min(r.right, reg.x + reg.w), y1 = Math.min(r.bottom, reg.y + reg.h);
            c.getContext('2d').drawImage(reg.img, (x0 - reg.x) * k, (y0 - reg.y) * k, (x1 - x0) * k, (y1 - y0) * k,
                x0 - r.left, y0 - r.top, x1 - x0, y1 - y0);
            // What is behind decides the text: dark over light content, light over dark (pages opt in with CSS).
            if (typeof reg.lum === 'number') {
                // A page that tints its glass dark (window.LG_TINT, 0-1) darkens what the text sits on.
                const tint = window.LG_TINT || 0, lum = reg.lum * (1 - tint) + 0.07 * tint;
                el.classList.toggle('lg-light', lum > 0.6);
                el.classList.toggle('lg-dark', lum <= 0.6);
            }
        }
    }

    // Where the glass elements over the desktop are (CSS px, this window), for the host to capture behind them.
    function glassRects() {
        const out = [];
        for (const [el, t] of tracked) {
            if (!t.under) continue;
            const r = el.getBoundingClientRect();
            if (r.width > 1 && r.height > 1) out.push({ x: Math.round(r.left), y: Math.round(r.top), w: Math.round(r.width), h: Math.round(r.height) });
        }
        return out;
    }

    function drawFrames() {
        if (!media || !wall) return;
        if (liveCanvas && media.naturalWidth) {
            // Whole-page backdrop (menus, Spotlight, Start): the live frame is exactly this window.
            const w = window.innerWidth, h = window.innerHeight;
            if (liveCanvas.width !== w || liveCanvas.height !== h) { liveCanvas.width = w; liveCanvas.height = h; }
            liveCanvas.getContext('2d').drawImage(media, 0, 0, w, h);
        }
        const vw = media.videoWidth || media.naturalWidth, vh = media.videoHeight || media.naturalHeight;
        if (!vw || !vh) return;
        // Cover the screen like the wallpaper player does, then crop each piece's part of it.
        const scale = Math.max(wall.sw / vw, wall.sh / vh);
        const offX = (wall.sw - vw * scale) / 2 - wall.winX, offY = (wall.sh - vh * scale) / 2 - wall.winY;
        for (const [el, t] of tracked) {
            const c = t.under && t.under.querySelector('canvas');
            if (!c) continue;
            const r = el.getBoundingClientRect();
            const w = Math.max(1, Math.round(r.width)), h = Math.max(1, Math.round(r.height));
            if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
            c.getContext('2d').drawImage(media, (r.left - offX) / scale, (r.top - offY) / scale, r.width / scale, r.height / scale, 0, 0, w, h);
        }
    }

    function stopMedia() {
        clearInterval(frameTimer);
        media?.remove();
        media = null;
        mediaUrl = null;
        for (const t of tracked.values()) t.under?.querySelector('canvas')?.remove();
    }

    function startMedia(url) {
        stopMedia();
        mediaUrl = url;
        const gif = /\.gif(\?|$)/i.test(url);
        media = document.createElement(gif ? 'img' : 'video');
        media.style.cssText = 'position:fixed;left:-4px;top:-4px;width:2px;height:2px;opacity:0;pointer-events:none';
        media.onerror = () => { if (mediaUrl === url) stopMedia(); }; // unplayable format: keep the still picture
        if (!gif) Object.assign(media, { muted: true, loop: true, autoplay: true, playsInline: true });
        // A fixed ~30 fps: requestVideoFrameCallback never fires for a video that is not visible on the page.
        frameTimer = setInterval(drawFrames, 33);
        media.src = url;
        document.body.append(media);
        for (const t of tracked.values()) if (t.under) addCanvas(t.under);
    }

    // Live frames of what is behind this window (the host streams them while it is open): the glass shows a
    // playing video or a scrolling page behind it, not a still. Each frame covers exactly this window.
    function setLiveFrame(src) {
        if (!media || media.dataset.live !== '1') {
            stopMedia();
            media = new Image();
            media.dataset.live = '1';
            mediaUrl = 'live';
            media.onload = drawFrames;
            for (const t of tracked.values()) if (t.under) addCanvas(t.under);
        }
        wall = Object.assign(wall || {}, { sw: window.innerWidth, sh: window.innerHeight, winX: 0, winY: 0 });
        media.src = src;
    }

    function liveBackdrop(on) {
        if (on && !liveCanvas) {
            liveCanvas = document.createElement('canvas');
            liveCanvas.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;z-index:-1;pointer-events:none';
            document.body.prepend(liveCanvas);
        } else if (!on && liveCanvas) {
            liveCanvas.remove();
            liveCanvas = null;
        }
    }

    document.addEventListener('visibilitychange', () => {
        if (media && media.play) document.hidden ? media.pause() : media.play().catch(() => { });
    });

    // { url, x, y, w, h, video?, sw, sh, winX, winY }: the wallpaper (a still, plus the moving file for video /
    // GIF wallpapers) and where it sits, in CSS px relative to this window.
    function setWallpaper(info) {
        wall = info && info.url ? info : null;
        const video = wall && wall.video ? wall.video : null;
        if (video !== mediaUrl) video ? startMedia(video) : stopMedia();
        for (const [el, t] of tracked) {
            if (!t.under) continue;
            if (wall && !liveRegions.length) applyWall(t.under); else t.under.style.backgroundImage = '';
            update(el);
        }
    }

    // Elements move (drag, centring as the Dock grows) without resizing: keep the slices aligned.
    setInterval(() => { if (wall) for (const [el, t] of tracked) if (t.under) update(el); }, 250);

    // Rebuilds every lens now (call after layout changes the page cannot observe, e.g. a show animation).
    function refresh() { for (const el of tracked.keys()) update(el); }

    // The lens for an element at its current size, as a CSS url() for backdrop-filter.
    function filterUrl(el) {
        const w = Math.round(el.offsetWidth), h = Math.round(el.offsetHeight);
        const r = Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, w / 2, h / 2);
        return w && h ? `url(#${filterFor(w, h, r)})` : '';
    }

    // The light under the pointer (liquidglass.css .lg-hot): where the pointer is over a glass piece.
    let hot = null;
    document.addEventListener('pointermove', e => {
        const el = e.target.closest && e.target.closest('.lg-host');
        if (hot && hot !== el) hot.classList.remove('lg-hot');
        hot = el;
        if (!el) return;
        const r = el.getBoundingClientRect();
        el.style.setProperty('--lg-mx', `${((e.clientX - r.left) / r.width * 100).toFixed(1)}%`);
        el.style.setProperty('--lg-my', `${((e.clientY - r.top) / r.height * 100).toFixed(1)}%`);
        el.classList.add('lg-hot');
    }, { passive: true });
    document.addEventListener('pointerleave', () => { hot?.classList.remove('lg-hot'); hot = null; });

    window.LiquidGlass = { wallpaper: () => wall, attach, detach, setWallpaper, setLiveFrame, liveBackdrop, setLiveRegions, glassRects, refresh, filterUrl, isAttached: el => tracked.has(el) };
})();
