'use strict';

window.onerror = (msg, url, line, col) => post({ action: 'js_error', error: `${msg} at ${line}:${col}` });

const ICON_BASE = 'https://smcache.wallpaperly/icons/';
const FIT_STYLES = ['liquid-fit', 'simple-fit', 'pill', 'islands', 'macos-light', 'macos-dark'];
const MAC_BASE = 'https://macos.wallpaperly/';
const isMac = () => document.body.classList.contains('macos');
const $ = id => document.getElementById(id);
const popup = $('popup');

let edge = 'bottom';
let items = [];
let popupFor = null;

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

const vertical = () => edge === 'left' || edge === 'right';

// ---------- Look ----------
function applyStyle(s) {
    edge = s.edge || 'bottom';
    const fit = FIT_STYLES.includes(s.style) || s.style.startsWith('desk-');
    // Velvet Desktop (desk-*) uses the macOS-style dock layout with its own look.
    const mac = s.style.startsWith('macos') || s.style.startsWith('desk');
    // Taskbar styles use the stylesheet's icon sizes: drop any size a macOS-style Dock left on the page.
    if (!mac) {
        document.documentElement.style.removeProperty('--icon');
        document.documentElement.style.removeProperty('--item');
        MAG.base = 46;
        MAG.max = 1.3;
    }
    // desk-<palette>[:<accent>]: the palette and accent classes come from hypr.css.
    const [pal, acc] = s.style.startsWith('desk-') ? s.style.slice(5).split(':') : [];
    document.body.className = `edge-${edge} style-${s.style} ${fit ? 'fit' : 'full'} ${vertical() ? 'vertical' : 'horizontal'}${mac ? ' macos' : ''}${pal ? ` desk pal-${pal}${acc ? ` acc-${acc}` : ''}` : ''}`;
    // Taskbar mod layout: apps centred or at the start / end of the bar, the clock island at its end or start.
    if (!mac) {
        document.body.classList.add(`align-${s.align || 'center'}`);
        document.body.classList.toggle('tray-start', !!s.trayStart);
    }
    document.documentElement.style.setProperty('--thick', `${Math.round(s.thickness || 48)}px`);
    // Blur slider: more blur = more frosted tint on top of the native acrylic.
    const pct = Math.max(1, Math.min(100, Number(s.blur) || 50));
    // Fitted islands have no native blur behind them, so they need a stronger frosted tint to read as glass.
    const base = fit ? 0.10 : 0.02;
    document.documentElement.style.setProperty('--tint', (base + pct / 100 * 0.16).toFixed(3));
    $('dock').className = vertical() ? 'vertical' : 'horizontal';
    // Liquid Glass styles: real lens glass over a slice of the wallpaper (shared liquidglass.js).
    const glass = GLASS_STYLES.includes(s.style);
    for (const id of ['appsShape', 'trayShape'])
        glass ? LiquidGlass.attach($(id), { wallpaper: true }) : LiquidGlass.detach($(id));
    closePopup();
    // A new look (or edge) lays the buttons out differently: draw the current apps again.
    if (lastApps) { appsSig = ''; queueApps(lastApps); }
    reportShapes();
}
const GLASS_STYLES = ['liquid', 'liquid-fit', 'islands', 'pill', 'macos-light', 'macos-dark'];

// ---------- Apps ----------
function icon(item) {
    if (item.icon) {
        const img = document.createElement('img');
        img.src = ICON_BASE + item.icon;
        img.draggable = false;
        img.onerror = () => img.replaceWith(letter(item.name));
        return img;
    }
    return letter(item.name);
}

function letter(name) {
    const d = document.createElement('div');
    d.className = 'letter';
    d.textContent = (name || '?').trim().charAt(0).toUpperCase();
    return d;
}

// macOS Dock icon: MacTahoe artwork when there is one, else the Windows icon on a rounded tile.
function macIcon(item) {
    if (item.themeIcon) {
        const img = document.createElement('img');
        img.src = MAC_BASE + item.themeIcon;
        img.draggable = false;
        img.onerror = () => img.replaceWith(tile(item));
        return img;
    }
    return tile(item);
}

function tile(item) {
    const t = document.createElement('div');
    t.className = 'tile';
    t.append(icon(item));
    return t;
}

function macButton(cls, title, content, onClick) {
    const b = document.createElement('button');
    b.className = 'item ' + cls;
    b.dataset.label = title;
    b.append(content);
    b.onclick = onClick;
    return b;
}

function renderMac(state) {
    const box = $('items');
    box.textContent = '';
    items.forEach((it, i) => {
        const b = macButton((it.running ? 'running' : '') + (it.active ? ' active' : ''), it.name, macIcon(it), () => {
            if (!it.running) bounce(b);
            onItemClick(it, b);
        });
        b.onauxclick = e => { if (e.button === 1) post({ action: 'launch', key: it.key }); };
        b.oncontextmenu = e => { e.preventDefault(); showContext(it, b); };
        box.append(b);
        // Launchpad right after Finder, like the macOS Dock.
        if (i === 0) {
            const img = document.createElement('img');
            img.src = MAC_BASE + 'icons/apps/view-app-grid.svg';
            box.append(macButton('launchpad', 'Apps', img, () => post({ action: 'launchpad' })));
        }
    });

    const sep = document.createElement('div');
    sep.className = 'mac-sep';
    box.append(sep);

    const trash = document.createElement('img');
    trash.src = MAC_BASE + `icons/places/user-trash${state.trashFull ? '-full' : ''}.svg`;
    const tb = macButton('trash', 'Papelera', trash, () => post({ action: 'trash' }));
    tb.oncontextmenu = e => {
        e.preventDefault();
        popup.textContent = '';
        popup.append(entry('Abrir', () => post({ action: 'trash' })));
        popup.append(entry('Vaciar Papelera…', () => post({ action: 'emptyTrash' })));
        openPopup({ key: '__trash' }, tb);
    };
    box.append(tb);
    restCenters = [];
    if (!hovering) resetMagnify();
    reportShapes();
}

function bounce(el) {
    el.classList.remove('bounce');
    void el.offsetWidth;
    el.classList.add('bounce');
    setTimeout(() => el.classList.remove('bounce'), 1600);
}

// ---------- macOS magnification ----------
const MAG = { base: 46, max: 1.3, reach: 110 };

// Velvet Desktop options: icon size and whether icons grow under the pointer.
function applyDockOptions(o) {
    if (!o) return;
    const size = Math.max(32, Math.min(72, Number(o.icon) || 46));
    MAG.base = size;
    MAG.max = o.magnify === false ? 1 : 1.35;
    document.documentElement.style.setProperty('--icon', `${size}px`);
    document.documentElement.style.setProperty('--item', `${size}px`);
    reportShapes();
}
let hovering = false;
let leaveTimer = null;

// Icon centres measured at rest: measuring while they grow would make the effect chase itself.
let restCenters = [];

function captureCenters() {
    resetMagnify();
    restCenters = [...$('items').querySelectorAll('.item')].map(el => {
        const r = el.getBoundingClientRect();
        return r.left + r.width / 2;
    });
}

function magnify(clientX) {
    const els = [...$('items').querySelectorAll('.item')];
    if (restCenters.length !== els.length) captureCenters();
    els.forEach((el, i) => {
        const d = Math.abs(clientX - restCenters[i]);
        const s = 1 + (MAG.max - 1) * Math.max(0, Math.cos(Math.min(d / MAG.reach, 1) * Math.PI / 2));
        el.style.setProperty('--mag', s.toFixed(3));
    });
}

function resetMagnify() {
    for (const el of $('items').querySelectorAll('.item')) el.style.setProperty('--mag', '1');
}

function showLabel(el) {
    const label = $('macLabel');
    if (!el || !el.dataset.label) { label.classList.add('hidden'); return; }
    label.textContent = el.dataset.label;
    label.classList.remove('hidden');
    const r = el.getBoundingClientRect();
    label.style.left = `${Math.round(r.left + r.width / 2 - label.offsetWidth / 2)}px`;
    label.style.top = `${Math.round(r.top - label.offsetHeight - 10)}px`;
}

$('appsShape').addEventListener('mouseenter', () => {
    if (!isMac()) return;
    clearTimeout(leaveTimer);
    if (!hovering) {
        hovering = true;
        captureCenters();
        // Room above the Dock for the magnified icons and the name label.
        post({ action: 'expand', on: true });
        reportShapes();
    }
});
$('appsShape').addEventListener('mousemove', e => {
    if (!isMac()) return;
    magnify(e.clientX);
    showLabel(e.target.closest('.item'));
});
document.addEventListener('mouseleave', () => {
    if (!isMac()) return;
    leaveTimer = setTimeout(() => {
        hovering = false;
        resetMagnify();
        showLabel(null);
        if (popup.classList.contains('hidden')) post({ action: 'expand', on: false });
        reportShapes();
    }, 120);
});

function renderApps(state) {
    items = state.items || [];
    if (state.tahoe && isMac()) {
        renderMac(state);
        return;
    }
    const box = $('items');
    box.textContent = '';
    for (const it of items) {
        const b = document.createElement('button');
        b.className = 'item' + (it.running ? ' running' : '') + (it.active ? ' active' : '');
        b.title = it.windows && it.windows.length === 1 ? it.windows[0].title : it.name;
        b.append(icon(it));
        b.onclick = () => onItemClick(it, b);
        b.onauxclick = e => { if (e.button === 1) post({ action: 'launch', key: it.key }); };
        b.oncontextmenu = e => { e.preventDefault(); showContext(it, b); };
        box.append(b);
    }
    if (popupFor) {
        const fresh = items.find(i => i.key === popupFor);
        // "__" menus (taskbar, trash) belong to no app: an apps refresh must not close them.
        if (!fresh && !popupFor.startsWith('__')) closePopup();
    }
    reportShapes();
}

function onItemClick(it, el) {
    const wins = it.windows || [];
    if (wins.length === 0) {
        post({ action: 'launch', key: it.key });
    } else if (wins.length === 1) {
        post({ action: 'activate', hwnd: wins[0].hwnd });
        closePopup();
    } else {
        showWindowList(it, el);
    }
}

// Apps updates arrive whenever any window changes (a title, the window in front). Rebuilding the buttons between
// mouse down and up dropped the click (and anchored a right-click menu to a button no longer on screen), so an
// update waits while a button is held, and identical updates are skipped.
let appsSig = '', pendingApps = null, pressedAt = 0, lastApps = null;
function queueApps(state) {
    lastApps = state;
    if (pressedAt && Date.now() - pressedAt < 4000) { pendingApps = state; return; }
    const sig = JSON.stringify(state);
    if (sig === appsSig) return;
    appsSig = sig;
    renderApps(state);
}
document.addEventListener('pointerdown', () => { pressedAt = Date.now(); }, true);
document.addEventListener('pointerup', () => {
    pressedAt = 0;
    if (!pendingApps) return;
    const s = pendingApps;
    pendingApps = null;
    setTimeout(() => queueApps(s), 0); // after this press's click / contextmenu
}, true);

// ---------- Pop-ups ----------
function showWindowList(it, anchor) {
    popup.textContent = '';
    popup.append(head(it.name));
    for (const w of it.windows) {
        const b = document.createElement('button');
        const t = document.createElement('span');
        t.textContent = w.title;
        b.append(icon(it), t);
        if (w.minimized) {
            const m = document.createElement('span');
            m.className = 'min';
            m.textContent = 'minimizada';
            b.append(m);
        }
        const x = document.createElement('span');
        x.className = 'close-x';
        x.textContent = '✕';
        x.title = 'Cerrar ventana';
        x.onclick = e => { e.stopPropagation(); post({ action: 'closeWindow', hwnd: w.hwnd }); };
        b.append(x);
        b.onclick = () => { post({ action: 'activate', hwnd: w.hwnd }); closePopup(); };
        b.querySelector('img, .letter').style.width = '18px';
        b.querySelector('img, .letter').style.height = '18px';
        popup.append(b);
    }
    openPopup(it, anchor);
}

function showContext(it, anchor) {
    popup.textContent = '';
    popup.append(entry(it.name, () => post({ action: 'launch', key: it.key })));
    popup.append(sep());
    popup.append(entry(it.pinned ? 'Desanclar de la barra' : 'Anclar a la barra',
        () => post({ action: it.pinned ? 'unpin' : 'pin', key: it.key })));
    if (it.running) {
        const n = (it.windows || []).length;
        popup.append(entry(n > 1 ? 'Cerrar todas las ventanas' : 'Cerrar ventana', () => post({ action: 'closeAll', key: it.key })));
    }
    openPopup(it, anchor);
}

function head(text) {
    const h = document.createElement('div');
    h.className = 'head';
    h.textContent = text;
    return h;
}

function entry(text, fn) {
    const b = document.createElement('button');
    const s = document.createElement('span');
    s.textContent = text;
    b.append(s);
    b.onclick = () => { fn(); closePopup(); };
    return b;
}

function sep() {
    const d = document.createElement('div');
    d.className = 'sep';
    return d;
}

// The window is only as big as the bar; ask the host for room first, then place the pop-up once it has grown.
let expandWaiter = null;

function openPopup(it, anchor) {
    popupFor = it.key;
    popup.classList.remove('hidden');
    popup.style.visibility = 'hidden';
    const before = vertical() ? window.innerWidth : window.innerHeight;
    post({ action: 'expand', on: true });

    clearInterval(expandWaiter);
    const started = Date.now();
    expandWaiter = setInterval(() => {
        const now = vertical() ? window.innerWidth : window.innerHeight;
        if (now > before + 50 || Date.now() - started > 400) {
            clearInterval(expandWaiter);
            if (popupFor === it.key) placePopup(anchor);
        }
    }, 16);
}

function placePopup(anchor) {
    const a = anchor.getBoundingClientRect();
    const d = $('dock').getBoundingClientRect();
    const pw = popup.offsetWidth, ph = popup.offsetHeight;
    const gap = 8;
    let x, y;
    switch (edge) {
        case 'left': x = d.right + gap; y = a.top + a.height / 2 - ph / 2; break;
        case 'right': x = d.left - pw - gap; y = a.top + a.height / 2 - ph / 2; break;
        case 'top': x = a.left + a.width / 2 - pw / 2; y = d.bottom + gap; break;
        default: x = a.left + a.width / 2 - pw / 2; y = d.top - ph - gap; break;
    }
    x = Math.max(6, Math.min(x, window.innerWidth - pw - 6));
    y = Math.max(6, Math.min(y, window.innerHeight - ph - 6));
    popup.style.left = `${Math.round(x)}px`;
    popup.style.top = `${Math.round(y)}px`;
    popup.style.visibility = 'visible';
    reportShapes();
}

function closePopup() {
    if (popup.classList.contains('hidden')) return;
    clearInterval(expandWaiter);
    popup.classList.add('hidden');
    popupFor = null;
    reportShapes();
    if (!hovering) post({ action: 'expand', on: false });
}

document.addEventListener('mousedown', e => {
    if (!popup.contains(e.target) && !e.target.closest('.item')) closePopup();
});
document.addEventListener('contextmenu', e => {
    e.preventDefault();
    // Bare Dock / taskbar (not an app): the Windows taskbar menu.
    if (!$('dock').contains(e.target) || e.target.closest('.item, .tray-btn, #popup')) return;
    popup.textContent = '';
    popup.append(entry('Administrador de tareas', () => post({ action: 'taskManager' })));
    popup.append(sep());
    popup.append(entry('Configuración de la barra de tareas', () => post({ action: 'taskbarSettings' })));
    const at = { getBoundingClientRect: () => new DOMRect(e.clientX, e.clientY, 1, 1) };
    openPopup({ key: '__taskbar' }, at);
});
document.addEventListener('keydown', e => { if (e.key === 'Escape') closePopup(); });

// ---------- Window shape (the host clips the window to these) ----------
function reportShapes() {
    // Room the clock island takes along the bar, so apps pushed to the same end stop before it.
    const t = $('trayShape').getBoundingClientRect();
    document.documentElement.style.setProperty('--trayw', `${Math.round((vertical() ? t.height : t.width) + 12)}px`);
    requestAnimationFrame(() => {
        const shapes = [];
        const add = (el, radius) => {
            if (!el || el.classList.contains('hidden')) return;
            const r = el.getBoundingClientRect();
            if (r.width > 0 && r.height > 0) shapes.push({ x: r.left, y: r.top, w: r.width, h: r.height, r: radius });
        };
        const radiusOf = el => {
            const cs = getComputedStyle(el);
            const v = parseFloat(cs.borderTopLeftRadius) || 0;
            const r = el.getBoundingClientRect();
            return Math.min(v, Math.min(r.width, r.height) / 2);
        };
        if (isMac() && hovering) {
            // While the pointer is on the Dock: the whole strip above it (magnified icons, name label).
            const r = $('appsShape').getBoundingClientRect();
            shapes.push({ x: r.left - 40, y: Math.max(0, r.top - 70), w: r.width + 80, h: window.innerHeight - Math.max(0, r.top - 70), r: 0 });
        } else if (document.body.classList.contains('desk') && edge === 'bottom') {
            // Velvet Desktop: the dock and its shoulders, down to the screen edge.
            const r = $('appsShape').getBoundingClientRect();
            shapes.push({ x: r.left - 12, y: r.top, w: r.width + 24, h: window.innerHeight - r.top, r: 0 });
        } else if (document.body.classList.contains('full')) {
            add($('dock'), 0);
        } else {
            add($('appsShape'), radiusOf($('appsShape')));
            add($('trayShape'), radiusOf($('trayShape')));
        }
        if (popup.style.visibility !== 'hidden') add(popup, 12);
        post({ action: 'shapes', shapes });
    });
}
window.addEventListener('resize', reportShapes);

// ---------- Tray ----------
const SVG = {
    wifi: '<svg viewBox="0 0 24 24"><path d="M12 18.5a1.75 1.75 0 1 1 0 3.5 1.75 1.75 0 0 1 0-3.5zM12 13c2 0 3.8.8 5.1 2.1l-1.4 1.4A5.2 5.2 0 0 0 12 15c-1.4 0-2.7.6-3.7 1.5l-1.4-1.4A7.2 7.2 0 0 1 12 13zm0-4.5c3.2 0 6.1 1.3 8.2 3.4l-1.4 1.4A9.6 9.6 0 0 0 12 10.5c-2.7 0-5.1 1.1-6.8 2.8l-1.4-1.4A11.6 11.6 0 0 1 12 8.5zM12 4c4.4 0 8.4 1.8 11.3 4.7l-1.4 1.4A14 14 0 0 0 12 6 14 14 0 0 0 2.1 10.1L.7 8.7A16 16 0 0 1 12 4z"/></svg>',
    lan: '<svg viewBox="0 0 24 24"><path d="M5 3h14v12h-6v2h3v4H8v-4h3v-2H5V3zm2 2v8h10V5H7z"/></svg>',
    off: '<svg viewBox="0 0 24 24"><path d="M2.3 3.7l1.4-1.4 18 18-1.4 1.4-3.4-3.4A2 2 0 0 1 12 22a1.75 1.75 0 0 1-1.2-3l-2.5-2.5-1.4-1.4A11.6 11.6 0 0 1 3.8 12L2.4 10.6A14 14 0 0 1 6 7.4L2.3 3.7zM12 4c4.4 0 8.4 1.8 11.3 4.7l-1.4 1.4A14 14 0 0 0 9.6 6.2L8 4.6c1.3-.4 2.6-.6 4-.6z"/></svg>',
    bat: p => `<svg viewBox="0 0 24 24"><path d="M3 7h16a1 1 0 0 1 1 1v2h1.5v4H20v2a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1zm1 2v6h14V9H4z"/><rect x="5" y="10" width="${Math.max(1, 12 * p / 100).toFixed(1)}" height="4"/></svg>`
};

function renderTray(t) {
    $('netIcon').innerHTML = !t.online ? SVG.off : (t.wifi ? SVG.wifi : SVG.lan);
    const bat = $('batIcon');
    if (t.battery === null || t.battery === undefined) {
        bat.classList.add('hidden');
    } else {
        bat.classList.remove('hidden');
        bat.innerHTML = SVG.bat(t.battery);
        bat.title = `${t.battery}%${t.charging ? ' (cargando)' : ''}`;
    }
    reportShapes();
}

function tickClock() {
    const now = new Date();
    $('time').textContent = now.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    $('date').textContent = vertical()
        ? now.toLocaleDateString('es-ES', { day: '2-digit', month: '2-digit' })
        : now.toLocaleDateString('es-ES', { day: '2-digit', month: '2-digit', year: 'numeric' });
}
setInterval(tickClock, 1000);
tickClock();

$('startBtn').onclick = () => {
    // The Start menu opens next to our button (the Windows taskbar one is hidden).
    const r = $('startBtn').getBoundingClientRect();
    post({ action: 'start', x: r.left, y: r.top, w: r.width, h: r.height });
};
$('statusBtn').onclick = () => {
    const r = $('statusBtn').getBoundingClientRect();
    post({ action: 'quickSettings', x: r.left, y: r.top, w: r.width, h: r.height });
};
// Apps running in the background (tray icons hidden behind the chevron): the hidden Windows taskbar opens them.
$('overflowBtn').onclick = () => post({ action: 'trayOverflow' });
$('clockBtn').onclick = () => post({ action: 'notifications' });
$('desktopBtn').onclick = () => post({ action: 'desktop' });

// ---------- Host ----------
function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;
    if (data.action === 'style') { applyStyle(data.state); tickClock(); }
    else if (data.action === 'apps') queueApps(data.state);
    else if (data.action === 'tray') renderTray(data.state);
    else if (data.action === 'closePopup') closePopup();
    else if (data.action === 'wallpaper') LiquidGlass.setWallpaper(data.state);
    else if (data.action === 'dockOptions') applyDockOptions(data.state);
    else if (data.action === 'frames') LiquidGlass.setLiveRegions(data.state || []);
}

// "Cristal en vivo": tell the host where the glass is (it captures what is behind it) and take its frames.
let lastGlassRects = '';
setInterval(() => {
    const rects = JSON.stringify(LiquidGlass.glassRects());
    if (rects === lastGlassRects) return;
    lastGlassRects = rects;
    post({ action: 'glass_rects', rects: JSON.parse(rects) });
}, 400);


if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
