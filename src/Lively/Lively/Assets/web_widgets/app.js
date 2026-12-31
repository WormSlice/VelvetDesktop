// Velvet Desktop Widgets Engine (Anti-Slop, Impeccable & Emil Kowalski Design)

const BRAND_SVGS = {
    chrome: `<svg viewBox="0 0 24 24" class="app-svg"><path fill="#EA4335" d="M12 2C6.48 2 2 6.48 2 12c0 1.25.23 2.45.66 3.56L6.5 8.76C7.54 6.54 9.57 5 12 5h8.48C18.66 3.19 15.49 2 12 2z"/><path fill="#4285F4" d="M12 5c2.43 0 4.46 1.54 5.5 3.76l3.84-6.8C18.66 3.19 15.49 2 12 2v3z"/><path fill="#FBBC05" d="M21.34 8.44C21.77 9.55 22 10.75 22 12c0 5.52-4.48 10-10 10-.94 0-1.84-.13-2.7-.37l3.84-6.65C13.62 14.9 14.77 15 16 15c2.76 0 5-2.24 5-5 0-.54-.09-1.07-.26-1.56h.6z"/><path fill="#34A853" d="M12 22c-5.52 0-10-4.48-10-10 0-1.25.23-2.45.66-3.56l5.73 9.93C9.43 19.46 10.66 20 12 20v2z"/><circle fill="#FFFFFF" cx="12" cy="12" r="5"/><circle fill="#4285F4" cx="12" cy="12" r="3.6"/></svg>`,
    edge: `<svg viewBox="0 0 24 24" class="app-svg"><path fill="#0C84D4" d="M21.9 14.5c-.3 4.2-3.8 7.5-8 7.5-4.4 0-8-3.6-8-8 0-1.7.5-3.3 1.5-4.6.4.7.9 1.4 1.5 2 0 .5-.1 1-.1 1.6 0 3.3 2.7 6 6 6 1.9 0 3.6-.9 4.7-2.3.8-.9 1.4-2 1.6-3.2.3.3.5.7.8 1z"/><path fill="#0FB5EE" d="M13.9 2c4.4 0 8 3.6 8 8 0 .8-.1 1.6-.3 2.3-.2 1.2-.8 2.3-1.6 3.2-1.1 1.4-2.8 2.3-4.7 2.3-3.3 0-6-2.7-6-6 0-.5.1-1.1.1-1.6C9.9 8.2 11.7 6.8 13.9 6.8c1.7 0 3.1.8 4 2 .4-.7.6-1.5.6-2.4 0-2.4-2-4.4-4.6-4.4z"/><path fill="#23E897" d="M13.9 6.8c-2.2 0-4 1.4-4.5 3.4-.6-.6-1.1-1.3-1.5-2C9 6.9 10.4 5.9 12 5.5c.6-.2 1.2-.3 1.9-.3 2.6 0 4.6 2 4.6 4.4 0 .9-.2 1.7-.6 2.4-.9-1.2-2.3-2-4-2z"/></svg>`,
    folder: `<svg viewBox="0 0 24 24" class="app-svg"><path fill="#FFA000" d="M20 6h-8l-2-2H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2z"/><path fill="#FFCA28" d="M20 8H4v10c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V8z"/></svg>`,
    terminal: `<svg viewBox="0 0 24 24" class="app-svg"><rect fill="#1E293B" width="22" height="18" x="1" y="3" rx="4"/><path stroke="#38BDF8" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M6 8l4 4-4 4M13 16h5"/></svg>`,
    code: `<svg viewBox="0 0 24 24" class="app-svg"><rect fill="#0284C7" width="22" height="20" x="1" y="2" rx="4"/><path fill="#FFFFFF" d="M8.5 7.5L4 12l4.5 4.5 1.4-1.4L6.8 12l3.1-3.1L8.5 7.5zm7 0l-1.4 1.4 3.1 3.1-3.1 3.1 1.4 1.4 4.5-4.5-4.5-4.5z"/></svg>`,
    music: `<svg viewBox="0 0 24 24" class="app-svg"><circle fill="#1DB954" cx="12" cy="12" r="11"/><path fill="#FFFFFF" d="M17.5 11.2c-2.3-1.4-6.1-1.5-8.4-.8-.4.1-.7-.1-.9-.4-.1-.4.1-.7.4-.9 2.6-.8 6.8-.7 9.5.9.3.2.4.6.2.9-.2.3-.6.4-.9.2zm-.1 2.8c-.2.3-.6.4-.9.2-1.9-1.2-4.8-1.5-7.1-.8-.3.1-.7-.1-.8-.4-.1-.3.1-.7.4-.8 2.6-.8 5.8-.4 8 1 .4.2.5.6.2.9zm-.3 2.7c-.2.2-.5.3-.8.1-1.6-1-3.6-1.2-6-.7-.3.1-.5-.1-.6-.4-.1-.3.1-.5.4-.6 2.6-.6 4.9-.3 6.7.8.3.2.3.5.1.8z"/></svg>`,
    settings: `<svg viewBox="0 0 24 24" class="app-svg"><circle fill="#64748B" cx="12" cy="12" r="11"/><path fill="#FFFFFF" d="M19.14 12.94c.04-.3.06-.61.06-.94 0-.32-.02-.64-.07-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.05.3-.09.63-.09.94s.02.64.07.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z"/></svg>`,
    calc: `<svg viewBox="0 0 24 24" class="app-svg"><rect fill="#F59E0B" width="20" height="22" x="2" y="1" rx="4"/><path fill="#FFFFFF" d="M6 4h12v4H6V4zm1 6h3v3H7v-3zm5 0h3v3h-3v-3zm-5 5h3v3H7v-3zm5 0h3v3h-3v-3zm5-5h2v8h-2v-8z"/></svg>`,
    notes: `<svg viewBox="0 0 24 24" class="app-svg"><rect fill="#06B6D4" width="18" height="22" x="3" y="1" rx="3"/><path fill="#FFFFFF" d="M7 6h10v2H7V6zm0 4h10v2H7v-2zm0 4h7v2H7v-2z"/></svg>`,
    generic: `<svg viewBox="0 0 24 24" class="app-svg"><rect fill="#8B5CF6" width="20" height="20" x="2" y="2" rx="5"/><circle fill="#FFFFFF" cx="12" cy="12" r="4"/></svg>`
};

function getAppSvg(name, exe) {
    const s = `${name || ''} ${exe || ''}`.toLowerCase();
    if (s.includes('chrome')) return BRAND_SVGS.chrome;
    if (s.includes('edge')) return BRAND_SVGS.edge;
    if (s.includes('explorer') || s.includes('archivo') || s.includes('file')) return BRAND_SVGS.folder;
    if (s.includes('terminal') || s.includes('wt') || s.includes('powershell') || s.includes('cmd')) return BRAND_SVGS.terminal;
    if (s.includes('code') || s.includes('vs') || s.includes('dev')) return BRAND_SVGS.code;
    if (s.includes('music') || s.includes('spotify') || s.includes('música')) return BRAND_SVGS.music;
    if (s.includes('settings') || s.includes('ajustes') || s.includes('config')) return BRAND_SVGS.settings;
    if (s.includes('calc') || s.includes('calculadora')) return BRAND_SVGS.calc;
    if (s.includes('note') || s.includes('bloc') || s.includes('notas')) return BRAND_SVGS.notes;
    return BRAND_SVGS.generic;
}

const SVGS = {
    clock: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10 10-4.5 10-10S17.5 2 12 2zm0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8 8 3.59 8 8-3.59 8-8 8zm.5-13H11v6l5.2 3.1.8-1.3-4.5-2.7V7z"/></svg>`,
    terminal: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2zm0 14H4V8h16v10zm-12.5-3.5l3.5-3.5-3.5-3.5 1.4-1.4 4.9 4.9-4.9 4.9-1.4-1.4zM13 15h6v2h-6v-2z"/></svg>`,
    browser: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-1 17.93c-3.95-.49-7-3.85-7-7.93 0-.62.08-1.21.21-1.79L9 15v1c0 1.1.9 2 2 2v1.93zm6.9-2.54c-.26-.81-1-1.39-1.9-1.39h-1v-3c0-.55-.45-1-1-1H8v-2h2c.55 0 1-.45 1-1V7h2c1.1 0 2-.9 2-2v-.41c2.93 1.19 5 4.06 5 7.41 0 2.08-.8 3.97-2.1 5.39z"/></svg>`,
    code: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M9.4 16.6L4.8 12l4.6-4.6L8 6l-6 6 6 6 1.4-1.4zm5.2 0l4.6-4.6-4.6-4.6L16 6l6 6-6 6-1.4-1.4z"/></svg>`,
    music: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"/></svg>`,
    settings: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M19.14 12.94c.04-.3.06-.61.06-.94 0-.32-.02-.64-.07-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.05.3-.09.63-.09.94s.02.64.07.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z"/></svg>`,
    folder: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M10 4H4c-1.1 0-1.99.9-1.99 2L2 18c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"/></svg>`,
    battery: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M15.67 4H14V2h-4v2H8.33C7.6 4 7 4.6 7 5.33v15.33C7 21.4 7.6 22 8.33 22h7.33c.74 0 1.34-.6 1.34-1.33V5.33C17 4.6 16.4 4 15.67 4zM15 20H9V6h6v14z"/></svg>`,
    sun: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M6.76 4.84l-1.8-1.79-1.41 1.41 1.79 1.79 1.42-1.41zM4 10.5H1v2h3v-2zm9-9.95h-2V3.5h2V.55zm7.45 3.91l-1.41-1.41-1.79 1.79 1.41 1.41 1.79-1.79zm-3.21 13.7l1.79 1.8 1.41-1.41-1.8-1.79-1.4 1.4zM20 10.5v2h3v-2h-3zm-8-5c-3.31 0-6 2.69-6 6s2.69 6 6 6 6-2.69 6-6-2.69-6-6-6zm-1 16.95h2V19.5h-2v2.95zm-7.45-3.91l1.41 1.41 1.79-1.8-1.41-1.41-1.79 1.8z"/></svg>`,
    cloud: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>`,
    rain: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M19.35 8.04C18.67 4.59 15.64 2 12 2 9.11 2 6.6 3.64 5.35 6.04 2.34 6.36 0 8.91 0 12c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96zM7 19l-1.5 3h2L9 19H7zm5 0l-1.5 3h2L14 19h-2zm5 0l-1.5 3h2L19 19h-2z"/></svg>`,
    snow: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M22 11h-4.17l3.24-3.24-1.41-1.42L15 11h-2V9l4.66-4.66-1.42-1.41L13 6.17V2h-2v4.17L7.76 2.93 6.34 4.34 11 9v2H9L4.34 6.34 2.93 7.76 6.17 11H2v2h4.17l-3.24 3.24 1.41 1.42L9 13h2v2l-4.66 4.66 1.42 1.41L11 17.83V22h2v-4.17l3.24 3.24 1.42-1.41L13 15v-2h2l4.66 4.66 1.41-1.42L17.83 13H22z"/></svg>`
};

const canvas = document.getElementById('widgets-canvas');
const taskbarIsland = document.getElementById('taskbar-island');
const contextMenu = document.getElementById('widget-context-menu');
const editorModal = document.getElementById('widget-editor-modal');

let activeWidgets = [];

window.onerror = function(msg, url, line, col, err) {
    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'js_error',
            error: `${msg} at ${line}:${col}`
        }));
    }
};

// 1. Initial Load & Setup
function init() {
    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.addEventListener('message', onHostMessage);
        window.chrome.webview.postMessage(JSON.stringify({ action: 'ready' }));
    }

    // Global right-click for widget context menu (capture phase to ensure widgets always handle it)
    window.addEventListener('contextmenu', onGlobalContextMenu, true);
    window.addEventListener('mousedown', onGlobalMouseDown);
    window.addEventListener('resize', notifyHitRegions);
    window.addEventListener('dragstart', e => e.preventDefault());

    // Live clock ticker
    setInterval(updateClocks, 1000);
}

function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') {
        try { data = JSON.parse(data); } catch { return; }
    }
    if (!data) return;

    if (data.action === 'wallpaper') {
        if (window.LiquidGlass) LiquidGlass.setWallpaper(data.wallpaper);
        return;
    }
    if (data.action === 'audio') {
        vizData = data.data;
        return;
    }
    if (data.action === 'live_data') {
        liveData = { media: data.media || null, bin: data.bin || null, sys: data.sys || null, user: data.user || null, info: data.info || null };
        document.querySelectorAll('.widget').forEach(updateBindings);
        return;
    }
    if (data.action === 'frames') {
        if (window.LiquidGlass) LiquidGlass.setLiveRegions(data.items || []);
        return;
    }
    if (data.action === 'load_widgets' || data.type === 'load_widgets') {
        renderAllWidgets(data.widgets || []);
    } else if (data.action === 'update_widget' || data.type === 'update_widget') {
        updateSingleWidget(data.widget);
    } else if (data.action === 'set_taskbar_island' || data.type === 'set_taskbar_island') {
        applyTaskbarIsland(data.mode, data.edge, data.x, data.y, data.width, data.height, data.blurPct || 50, !!data.fit, data.tray || null);
    } else if (data.action === 'request_hit_regions' || data.type === 'request_hit_regions') {
        notifyHitRegions();
    } else if (data.action === 'close_menu' || data.type === 'close_menu') {
        hideContextMenu();
    } else if (data.action === 'modifier') {
        document.body.classList.toggle('alt-held', !!data.alt);
    }
}

// ---------- Placing: centre, the 25 / 75 lines, corners ----------
const PLACES = [
    ['center', 'Centro'],
    ['left', 'A la izquierda (25 %)'],
    ['right', 'A la derecha (75 %)'],
    ['top', 'Arriba (25 %)'],
    ['bottom', 'Abajo (75 %)'],
    ['tl', 'Esquina superior izquierda'],
    ['tr', 'Esquina superior derecha'],
    ['bl', 'Esquina inferior izquierda'],
    ['br', 'Esquina inferior derecha'],
]
// Room kept at the edges (more at the bottom, where the taskbar or dock is).
const EDGE = { side: 32, top: 32, bottom: 76 };

function placeWidget(id, key) {
    const el = document.getElementById(`widget-${id}`);
    const w = activeWidgets.find(item => item.Id === id);
    if (!el || !w) return;
    const r = el.getBoundingClientRect(); // the widget as seen: scaled and turned
    const W = window.innerWidth, H = window.innerHeight;
    const half = { x: r.width / 2, y: r.height / 2 };
    const at = {
        center: [W / 2, H / 2], left: [W * 0.25, H / 2], right: [W * 0.75, H / 2], top: [W / 2, H * 0.25], bottom: [W / 2, H * 0.75],
        tl: [EDGE.side + half.x, EDGE.top + half.y], tr: [W - EDGE.side - half.x, EDGE.top + half.y],
        bl: [EDGE.side + half.x, H - EDGE.bottom - half.y], br: [W - EDGE.side - half.x, H - EDGE.bottom - half.y],
    }[key];
    if (!at) return;
    const x = Math.round((parseFloat(el.style.left) || 0) + at[0] - (r.left + half.x));
    const y = Math.round((parseFloat(el.style.top) || 0) + at[1] - (r.top + half.y));
    el.classList.add('placing'); // glides there
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    setTimeout(() => { el.classList.remove('placing'); notifyHitRegions(); }, 520);
    w.PosX = x;
    w.PosY = y;
    if (window.chrome && window.chrome.webview)
        window.chrome.webview.postMessage(JSON.stringify({ action: 'update_position', id, x, y }));
}

// While dragging, the widget's centre clicks onto the screen's centre and 25 / 75 lines (Ctrl moves it freely).
const SNAP = 14;
let guideX, guideY;
function snapDrag(el, left, top, free) {
    guideX ??= Object.assign(document.body.appendChild(document.createElement('div')), { className: 'snap-guide v' });
    guideY ??= Object.assign(document.body.appendChild(document.createElement('div')), { className: 'snap-guide h' });
    const r = el.getBoundingClientRect();
    const cx = r.left + r.width / 2 + (left - (parseFloat(el.style.left) || 0));
    const cy = r.top + r.height / 2 + (top - (parseFloat(el.style.top) || 0));
    const W = window.innerWidth, H = window.innerHeight;
    const nx = free ? null : [W * 0.25, W / 2, W * 0.75].find(v => Math.abs(cx - v) < SNAP);
    const ny = free ? null : [H * 0.25, H / 2, H * 0.75].find(v => Math.abs(cy - v) < SNAP);
    guideX.style.left = `${nx ?? -10}px`;
    guideX.classList.toggle('on', nx != null);
    guideY.style.top = `${ny ?? -10}px`;
    guideY.classList.toggle('on', ny != null);
    return { left: nx != null ? left + nx - cx : left, top: ny != null ? top + ny - cy : top };
}
function hideGuides() {
    guideX?.classList.remove('on');
    guideY?.classList.remove('on');
}

// 2. Taskbar Island Mode Manager - Multi-Edge Adaptive Liquid Glass
// Modes: liquid_glass, simple_taskbar, pill. `fit` = the rect covers only Start..last app (not the whole bar);
// `tray` (optional) = second island over the notification area.
function applyTaskbarIsland(mode, edge, x, y, width, height, blurPct = 50, fit = false, tray = null) {
    const trayIsland = document.getElementById('taskbar-island-tray');
    if (trayIsland) {
        if (mode && tray && tray.width > 0 && tray.height > 0) {
            styleIsland(trayIsland, mode, edge, tray.x, tray.y, tray.width, tray.height, blurPct, true);
        } else {
            trayIsland.className = 'tb-island hidden';
            trayIsland.innerHTML = '';
        }
    }
    styleIsland(taskbarIsland, mode, edge, x, y, width, height, blurPct, fit);
}

function styleIsland(island, mode, edge, x, y, width, height, blurPct, fit) {
    if (!island) return;
    island.classList.remove('simple-taskbar', 'liquid-glass', 'pos-bottom', 'pos-top', 'pos-left', 'pos-right', 'is-floating', 'is-pill', 'hidden');

    if (mode === 'simple_taskbar') {
        island.classList.add('simple-taskbar');
    } else if (mode === 'liquid_glass' || mode === 'pill') {
        island.classList.add('liquid-glass');
        if (mode === 'pill') island.classList.add('is-pill');
    } else {
        island.classList.add('hidden');
        island.innerHTML = '';
        return;
    }

    const e = (edge || 'bottom').toLowerCase();
    island.classList.add(`pos-${e}`);
    if (fit) island.classList.add('is-floating');
    const taskbarIsland = island;

    const pct = Math.max(1, Math.min(100, Number(blurPct) || 50));
    const primaryBlurPx = Math.max(0.1, (pct / 50) * 8);
    const secondaryBlurPx = Math.max(0.05, (pct / 50) * 1);
    const bgAlpha = Math.max(0, ((pct - 20) / 80) * 0.15);

    taskbarIsland.style.setProperty('--lg-blur-pct', pct);
    taskbarIsland.style.setProperty('--lg-blur-val', `${primaryBlurPx.toFixed(2)}px`);
    taskbarIsland.style.setProperty('--lg-secondary-blur', `${secondaryBlurPx.toFixed(2)}px`);
    taskbarIsland.style.setProperty('--lg-bg-alpha', `${Math.max(0, bgAlpha).toFixed(3)}`);

    // Inset authentic optical meniscus and caustic elements
    if (mode === 'liquid_glass' || mode === 'pill') {
        taskbarIsland.innerHTML = `
            <div class="glass-caustic-layer"></div>
            <div class="glass-specular-highlight"></div>
            <div class="glass-liquid-droplet-rim"></div>
        `;
    } else {
        taskbarIsland.innerHTML = '';
    }

    if (width > 0 && height > 0) {
        // Full bar: inset 3px all around. Fitted: hug the icons, with breathing room along the bar.
        const vertical = e === 'left' || e === 'right';
        const across = fit ? 2 : 3;
        const along = fit ? -6 : 3;
        const mx = vertical ? across : along;
        const my = vertical ? along : across;
        // Keep 3px off the screen edges so the rounded corners are never cut (e.g. a tray island at the very end).
        const left = Math.max(3, x + mx);
        const top = Math.max(3, y + my);
        const right = Math.min(window.innerWidth - 3, x + width - mx);
        const bottom = Math.min(window.innerHeight - 3, y + height - my);
        taskbarIsland.style.left = `${Math.round(left)}px`;
        taskbarIsland.style.top = `${Math.round(top)}px`;
        taskbarIsland.style.width = `${Math.round(right - left)}px`;
        taskbarIsland.style.height = `${Math.round(bottom - top)}px`;
        taskbarIsland.style.transform = 'none';
        taskbarIsland.style.right = 'auto';
        taskbarIsland.style.bottom = 'auto';
    } else {
        // Fallback responsive layouts based on screen edge
        if (e === 'top') {
            taskbarIsland.style.top = '4px';
            taskbarIsland.style.bottom = 'auto';
            taskbarIsland.style.left = '50%';
            taskbarIsland.style.right = 'auto';
            taskbarIsland.style.transform = 'translateX(-50%)';
            taskbarIsland.style.width = 'min(94vw, 1200px)';
            taskbarIsland.style.height = '46px';
        } else if (e === 'left') {
            taskbarIsland.style.left = '4px';
            taskbarIsland.style.right = 'auto';
            taskbarIsland.style.top = '50%';
            taskbarIsland.style.bottom = 'auto';
            taskbarIsland.style.transform = 'translateY(-50%)';
            taskbarIsland.style.width = '52px';
            taskbarIsland.style.height = 'min(94vh, 880px)';
        } else if (e === 'right') {
            taskbarIsland.style.right = '4px';
            taskbarIsland.style.left = 'auto';
            taskbarIsland.style.top = '50%';
            taskbarIsland.style.bottom = 'auto';
            taskbarIsland.style.transform = 'translateY(-50%)';
            taskbarIsland.style.width = '52px';
            taskbarIsland.style.height = 'min(94vh, 880px)';
        } else {
            // Default Bottom
            taskbarIsland.style.bottom = '4px';
            taskbarIsland.style.top = 'auto';
            taskbarIsland.style.left = '50%';
            taskbarIsland.style.right = 'auto';
            taskbarIsland.style.transform = 'translateX(-50%)';
            taskbarIsland.style.width = 'min(94vw, 1200px)';
            taskbarIsland.style.height = '48px';
        }
    }
}

// 3. Widget Hit-Testing Synchronization with Win32 C#
function getWidgetHitRects() {
    const rects = [];
    document.querySelectorAll('.widget').forEach(el => {
        const r = el.getBoundingClientRect();
        if (r.width > 0 && r.height > 0) {
            rects.push({
                x: Math.round(r.left),
                y: Math.round(r.top),
                width: Math.round(r.width),
                height: Math.round(r.height)
            });
        }
    });

    if (contextMenu && !contextMenu.classList.contains('hidden')) {
        contextMenu.querySelectorAll('.wcm-sub:not(.hidden)').forEach(sub => {
            const r = sub.getBoundingClientRect();
            rects.push({ x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: Math.round(r.height) });
        });
        const mr = contextMenu.getBoundingClientRect();
        if (mr.width > 0 && mr.height > 0) {
            rects.push({
                x: Math.round(mr.left),
                y: Math.round(mr.top),
                width: Math.round(mr.width),
                height: Math.round(mr.height)
            });
        }
    }

    if (toastEl && toastEl.classList.contains('on')) {
        const tr = toastEl.getBoundingClientRect();
        rects.push({ x: Math.round(tr.left), y: Math.round(tr.top), width: Math.round(tr.width), height: Math.round(tr.height) });
    }

    if (editorModal && !editorModal.classList.contains('hidden')) {
        const er = editorModal.getBoundingClientRect();
        if (er.width > 0 && er.height > 0) {
            rects.push({
                x: Math.round(er.left),
                y: Math.round(er.top),
                width: Math.round(er.width),
                height: Math.round(er.height)
            });
        }
    }
    return rects;
}

function notifyHitRegions() {
    if (!window.chrome || !window.chrome.webview) return;
    const rects = getWidgetHitRects();
    window.chrome.webview.postMessage(JSON.stringify({
        action: 'update_hit_regions',
        rects: rects,
        // Locked widgets let clicks through to what is under them (the host does it while the pointer is there).
        locked: getLockedRects()
    }));
}

function getLockedRects() {
    const rects = [];
    document.querySelectorAll('.widget.locked').forEach(el => {
        const r = el.getBoundingClientRect();
        if (r.width > 0 && r.height > 0)
            rects.push({ x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: Math.round(r.height) });
    });
    return rects;
}

// A short note at the bottom of the screen (part of the window's visible area while it shows).
let toastEl = null, toastTimer = 0;
function showToast(text) {
    toastEl ??= Object.assign(document.body.appendChild(document.createElement('div')), { className: 'wl-toast' });
    toastEl.textContent = text;
    toastEl.classList.add('on');
    notifyHitRegions();
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toastEl.classList.remove('on'); setTimeout(notifyHitRegions, 300); }, 4200);
}

// 4. Widget Rendering
function renderAllWidgets(widgets) {
    activeWidgets = widgets || [];
    canvas.innerHTML = '';
    activeWidgets.forEach(w => {
        if (w.IsActive) {
            renderWidget(w);
        }
    });
    notifyHitRegions();
    requestAnimationFrame(notifyHitRegions);
    setTimeout(notifyHitRegions, 150);
    setTimeout(notifyHitRegions, 500);
}

function renderWidget(w) {
    let el = document.getElementById(`widget-${w.Id}`);
    let isNew = false;
    if (!el) {
        el = document.createElement('div');
        el.id = `widget-${w.Id}`;
        canvas.appendChild(el);
        isNew = true;
    }

    el.className = 'widget';
    el.widgetData = w;

    applyWidgetProperties(el, w);
    renderWidgetContent(el, w);
    ensureRotateHandle(el);
    updateSingleWidgetBindings(el);

    const card = el.querySelector('.lg-template-card');
    if (card) {
        applyWidgetBlurStyle(card, w);
    }

    if (isNew) {
        attachDragEvents(el);
    }
}

function applyWidgetProperties(el, w) {
    const posX = (w.PosX !== undefined && !isNaN(w.PosX)) ? w.PosX : 100;
    const posY = (w.PosY !== undefined && !isNaN(w.PosY)) ? w.PosY : 100;
    el.style.left = `${posX}px`;
    el.style.top = `${posY}px`;
    el.style.opacity = w.Opacity !== undefined ? w.Opacity : 0.98;
    el.style.transform = widgetTransform(w);

    if (w.AccentColor) {
        el.style.setProperty('--accent', w.AccentColor);
    }

    if (w.IsLocked) {
        el.classList.add('locked');
    } else {
        el.classList.remove('locked');
    }

    applyWidgetTheme(el, w.VisualTheme, w.Id);
    applyWidgetBlurStyle(el, w);
}

function applyWidgetBlurStyle(targetEl, w) {
    if (!targetEl) return;
    const isLiquid = (w.VisualTheme || '').toLowerCase().includes('liquid') || 
                     (w.VisualTheme || '').toLowerCase().includes('glass') || 
                     (w.Id || '').toLowerCase().includes('liquidglass') ||
                     (w.Id || '').toLowerCase().includes('toca');
    
    const blurPct = (w.GlassBlur !== undefined && !isNaN(w.GlassBlur)) ? Number(w.GlassBlur) : 50;
    
    if (isLiquid) {
        const primaryBlurPx = Math.max(0.1, (blurPct / 50) * 8);
        const secondaryBlurPx = Math.max(0.05, (blurPct / 50) * 1);
        const bgAlpha = Math.max(0, ((blurPct - 20) / 80) * 0.15);
        
        targetEl.style.setProperty('--lg-blur-pct', blurPct);
        targetEl.style.setProperty('--lg-blur-val', `${primaryBlurPx.toFixed(2)}px`);
        targetEl.style.setProperty('--lg-secondary-blur', `${secondaryBlurPx.toFixed(2)}px`);
        targetEl.style.setProperty('--lg-bg-alpha', `${Math.max(0, bgAlpha).toFixed(3)}`);
    } else {
        targetEl.style.removeProperty('--lg-blur-pct');
        targetEl.style.removeProperty('--lg-blur-val');
        targetEl.style.removeProperty('--lg-bg-alpha');
        targetEl.style.removeProperty('--lg-secondary-blur');
    }
}

function applyWidgetTheme(el, theme, widgetId) {
    el.classList.remove('theme-minimal', 'theme-glass', 'theme-liquid-glass', 'theme-neon', 'theme-flat', 'theme-text-glass', 'theme-text-invert', 'theme-hypr', 'theme-ink');
    const wid = (widgetId || '').toLowerCase();
    const t = (theme || '').toLowerCase();
    if (t.includes('tinta')) {
        // Dark ink for light wallpapers: the same widget, black and without glow.
        el.classList.add('theme-minimal', 'theme-ink');
    } else if (t.includes('letras') && t.includes('invert')) {
        el.classList.add('theme-text-invert');
    } else if (t.includes('letras')) {
        el.classList.add('theme-text-glass');
    } else if (t.includes('glass')) {
        el.classList.add('theme-glass', 'theme-liquid-glass');
    } else if (t.includes('plano') || t.includes('flat')) {
        el.classList.add('theme-flat');
    } else {
        el.classList.add('theme-minimal');
    }
}

function renderWidgetContent(el, w) {
    const id = (w.Id || '').toLowerCase();

    el.classList.remove(
        'widget-clock', 'widget-dualbar', 'widget-dock', 
        'widget-pills', 'widget-folder', 'widget-system', 
        'widget-battery', 'widget-search', 'widget-notes',
        'widget-editorial-todayis', 'widget-spacedday', 'widget-greeting',
        'widget-nowplaying', 'widget-weatherorb', 'widget-recyclebin',
        'widget-analog', 'widget-monthcal', 'widget-dotmatrix', 'widget-rings', 'widget-quote',
        'widget-pixelclock', 'widget-hearts', 'widget-arcade',
        'widget-worldclock', 'widget-yearprogress', 'widget-pomodoro', 'widget-forecast', 'widget-moonphase', 'widget-countdown', 'widget-weekstrip',
        'widget-riceprofile', 'widget-neofetch', 'widget-ricegauges', 'widget-riceplayer', 'widget-hyprlock', 'widget-ricepower',
        'widget-aesthmonth', 'widget-musiccard', 'widget-topviz', 'widget-musicmini', 'widget-powermini',
        'widget-geoday', 'widget-geovert', 'widget-tategaki', 'widget-magazine', 'widget-handwrite', 'widget-condensed', 'widget-outlineday',
        'widget-timewords', 'widget-monoline', 'widget-bilingual', 'widget-dateblock', 'widget-textring', 'widget-geogreet'
    );

    if (id.includes('folder') || id.includes('appfolder') || w.IsFolderWidget) {
        el.classList.add('widget-folder');
        renderFolderWidget(el, w);
        return;
    }

    let html = '';
    const extra = EXTRA_WIDGETS.find(x => id.includes(x.key));
    if (extra) {
        el.classList.add(extra.cls);
        html = extra.build(w);
        if (extra.live) subscribeLiveData();
    } else if (id.includes('spacedday')) {
        el.classList.add('widget-spacedday');
        html = buildSpacedDayHTML(w);
    } else if (id.includes('greeting')) {
        el.classList.add('widget-greeting');
        html = buildGreetingHTML(w);
    } else if (id.includes('nowplaying')) {
        el.classList.add('widget-nowplaying');
        html = buildNowPlayingHTML(w);
        subscribeLiveData();
    } else if (id.includes('weatherorb')) {
        el.classList.add('widget-weatherorb');
        html = buildWeatherOrbHTML(w);
    } else if (id.includes('recyclebin')) {
        el.classList.add('widget-recyclebin');
        html = buildRecycleBinHTML(w);
        subscribeLiveData();
    } else if (id.includes('todayis') || id.includes('editorial')) {
        el.classList.add('widget-editorial-todayis');
        html = buildEditorialTodayIsHTML(w);
    } else if (id.includes('dualbar') || id.includes('clock5')) {
        el.classList.add('widget-dualbar');
        html = buildDualBarClockHTML(w);
    } else if (id.includes('dock') || id.includes('bar')) {
        el.classList.add('widget-dock');
        html = buildDockHTML(w);
    } else if (id.includes('pills') || id.includes('weatherclock')) {
        el.classList.add('widget-pills');
        html = buildPillsHTML(w);
    } else if (id.includes('system')) {
        el.classList.add('widget-system');
        html = buildSystemHTML(w);
    } else if (id.includes('battery')) {
        el.classList.add('widget-battery');
        html = buildBatteryHTML(w);
    } else {
        el.classList.add('widget-clock');
        html = buildClockHTML(w);
    }

    const isGlass = (w.VisualTheme || '').toLowerCase().includes('glass') && !(w.VisualTheme || '').toLowerCase().includes('letras');
    if (isGlass) {
        el.innerHTML = `
            <div class="glass-caustic-layer"></div>
            <div class="glass-specular-highlight"></div>
            <div class="glass-liquid-droplet-rim"></div>
            <div class="glass-content-wrap">
                ${html}
            </div>
        `;
    } else {
        el.innerHTML = `
            <div class="glass-content-wrap">
                ${html}
            </div>
        `;
    }
}

function updateSingleWidgetBindings(el) {
    updateBindings(el);
    markTextNodes(el);
}

function updateSingleWidget(w) {
    if (!w) return;
    const idx = activeWidgets.findIndex(item => item.Id === w.Id);
    if (idx >= 0) activeWidgets[idx] = w;
    else activeWidgets.push(w);

    let existing = document.getElementById(`widget-${w.Id}`);
    if (!w.IsActive) {
        if (existing) existing.remove();
        notifyHitRegions();
        return;
    }

    if (!existing) {
        renderWidget(w);
        notifyHitRegions();
        return;
    }

    existing.widgetData = w;
    applyWidgetProperties(existing, w);
    renderWidgetContent(existing, w);
    ensureRotateHandle(existing);
    updateSingleWidgetBindings(existing);
    notifyHitRegions();
}

// ---------- Rotation: a knob in the corner turns the widget around its own centre ----------
const ROT_SNAP = 15;

function widgetTransform(w) {
    const s = w.Scale || 1.0, r = Number(w.Rotation) || 0;
    // Scaled from the top-left corner (as before), turned around its centre (percentages are of its own box).
    return `scale(${s}) translate(50%, 50%) rotate(${r}deg) translate(-50%, -50%)`;
}

function ensureRotateHandle(el) {
    if (el.querySelector(':scope > .rot-handle')) return;
    const h = document.createElement('div');
    h.className = 'rot-handle';
    h.title = 'Arrastra para girar · Mayús: de 15 en 15 · Doble clic: recto';
    h.innerHTML = '<span class="rot-ico">\uE7AD</span><span class="rot-val"></span>';
    el.appendChild(h);
    h.addEventListener('dblclick', e => {
        e.stopPropagation();
        if (el.widgetData && !el.widgetData.IsLocked) applyWidgetPatch(el.widgetData.Id, { Rotation: 0 });
    });
    h.addEventListener('pointerdown', e => {
        const w = el.widgetData;
        if (e.button !== 0 || !w || w.IsLocked) return;
        e.stopPropagation(); // no dragging the widget
        e.preventDefault();
        const r = el.getBoundingClientRect();
        const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
        const a0 = Math.atan2(e.clientY - cy, e.clientX - cx);
        const start = Number(w.Rotation) || 0;
        let angle = start;
        el.classList.add('rotating');
        document.body.style.pointerEvents = 'auto';
        if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify({ action: 'drag_start' }));
        try { h.setPointerCapture(e.pointerId); } catch { }
        const val = h.querySelector('.rot-val');
        const move = ev => {
            let a = start + (Math.atan2(ev.clientY - cy, ev.clientX - cx) - a0) * 180 / Math.PI;
            a = ((a % 360) + 540) % 360 - 180; // -180..180
            // Clicks into place near 0, 15, 30... (always with Shift).
            const snapped = Math.round(a / ROT_SNAP) * ROT_SNAP;
            if (ev.shiftKey || Math.abs(a - snapped) < 3) a = snapped;
            angle = Math.round(a);
            w.Rotation = angle;
            el.style.transform = widgetTransform(w);
            val.textContent = `${angle}°`;
        };
        const up = () => {
            h.removeEventListener('pointermove', move);
            h.removeEventListener('pointerup', up);
            h.removeEventListener('pointercancel', up);
            el.classList.remove('rotating');
            val.textContent = '';
            document.body.style.pointerEvents = 'none';
            // Unchanged (a plain click): no save, so a double click still reaches the knob.
            if (angle !== start) applyWidgetPatch(w.Id, { Rotation: angle });
            if (window.chrome && window.chrome.webview)
                window.chrome.webview.postMessage(JSON.stringify({ action: 'drag_end', rects: getWidgetHitRects() }));
            requestAnimationFrame(notifyHitRegions);
        };
        h.addEventListener('pointermove', move);
        h.addEventListener('pointerup', up);
        h.addEventListener('pointercancel', up);
    });
}

// --- Date & Time Formatting ---
function formatTimeString(w, date) {
    const is24h = w.Is24Hour !== false;
    const showSec = w.ShowSeconds === true;

    let hours = date.getHours();
    let minutes = String(date.getMinutes()).padStart(2, '0');
    let seconds = String(date.getSeconds()).padStart(2, '0');
    let ampm = '';

    if (!is24h) {
        ampm = hours >= 12 ? ' PM' : ' AM';
        hours = hours % 12;
        hours = hours ? hours : 12;
    }

    const hh = String(hours).padStart(2, '0');
    if (showSec) {
        return `${hh}:${minutes}:${seconds}${ampm}`;
    }
    return `${hh}:${minutes}${ampm}`;
}

function formatDayString(w, date) {
    const lang = (w.Language || 'es').toLowerCase() === 'en' ? 'en-US' : 'es-ES';
    return date.toLocaleDateString(lang, { weekday: 'long' });
}

function formatDateString(w, date) {
    const lang = (w.Language || 'es').toLowerCase() === 'en' ? 'en-US' : 'es-ES';
    return date.toLocaleDateString(lang, { day: 'numeric', month: 'long' });
}


// --- Widget HTML Builders ---

function buildClockHTML(w) {
    const now = new Date();
    const timeStr = formatTimeString(w, now);
    const dayStr = formatDayString(w, now);
    const dateStr = formatDateString(w, now);

    return `
        <div class="clock-day">${dayStr}</div>
        <div class="clock-time">${timeStr}</div>
        <div class="clock-date">${dateStr}</div>
    `;
}

function buildDualBarClockHTML(w) {
    const now = new Date();
    let hours = now.getHours();
    if (w.Is24Hour === false) {
        hours = hours % 12;
        hours = hours ? hours : 12;
    }
    const hh = String(hours).padStart(2, '0');
    const mm = String(now.getMinutes()).padStart(2, '0');

    return `
        <div class="dualbar-col">
            <div class="dualbar-num">${hh}</div>
            <div class="dualbar-line"></div>
        </div>
        <div class="dualbar-col">
            <div class="dualbar-line-outline"></div>
            <div class="dualbar-num">${mm}</div>
        </div>
    `;
}

// Live weather (Open-Meteo, no API key). Cached per location + unit and refreshed every 15 minutes.
const WEATHER_TTL_MS = 15 * 60 * 1000;
const weatherCache = {};

const WEATHER_CODES = [
    // [max code, es, en, icon]
    [0, 'Despejado', 'Clear', 'sun'],
    [2, 'Parcialmente nublado', 'Partly cloudy', 'cloud'],
    [3, 'Nublado', 'Cloudy', 'cloud'],
    [48, 'Niebla', 'Fog', 'cloud'],
    [57, 'Llovizna', 'Drizzle', 'rain'],
    [67, 'Lluvia', 'Rain', 'rain'],
    [77, 'Nieve', 'Snow', 'snow'],
    [82, 'Chubascos', 'Showers', 'rain'],
    [86, 'Nevadas', 'Snow showers', 'snow'],
    [99, 'Tormenta', 'Thunderstorm', 'rain']
];

function isFahrenheit(w) {
    return (w.TemperatureUnit || '').toUpperCase() === 'F';
}

function weatherKey(w) {
    const city = (w.CityName || 'Local').trim().toLowerCase();
    return `${city}|${isFahrenheit(w) ? 'F' : 'C'}`;
}

function getWeather(w) {
    const key = weatherKey(w);
    const entry = weatherCache[key];
    if (!entry || (!entry.loading && Date.now() - entry.time > WEATHER_TTL_MS)) {
        weatherCache[key] = { ...(entry || {}), loading: true, time: Date.now() };
        fetchWeather(w, key);
    }
    return weatherCache[key];
}

function getLocalCoords() {
    return new Promise((resolve, reject) => {
        if (!navigator.geolocation) return reject(new Error('no geolocation'));
        navigator.geolocation.getCurrentPosition(
            p => resolve({ lat: p.coords.latitude, lon: p.coords.longitude, name: '' }),
            reject,
            { timeout: 10000, maximumAge: 60 * 60 * 1000 });
    });
}

async function getCityCoords(city, lang) {
    const url = `https://geocoding-api.open-meteo.com/v1/search?count=1&language=${lang}&name=${encodeURIComponent(city)}`;
    const res = await fetch(url);
    const data = await res.json();
    const r = data && data.results && data.results[0];
    if (!r) throw new Error('city not found');
    return { lat: r.latitude, lon: r.longitude, name: r.name };
}

async function fetchWeather(w, key) {
    const lang = (w.Language || 'es').toLowerCase() === 'en' ? 'en' : 'es';
    const city = (w.CityName || '').trim();
    try {
        const coords = city && city.toLowerCase() !== 'local' ? await getCityCoords(city, lang) : await getLocalCoords();
        const unit = isFahrenheit(w) ? 'fahrenheit' : 'celsius';
        const url = `https://api.open-meteo.com/v1/forecast?latitude=${coords.lat}&longitude=${coords.lon}&current=temperature_2m,weather_code,apparent_temperature,relative_humidity_2m,wind_speed_10m,wind_direction_10m,uv_index,is_day,precipitation&hourly=temperature_2m,precipitation_probability,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_probability_max&forecast_days=7&timezone=auto&temperature_unit=${unit}`;
        const res = await fetch(url);
        const data = await res.json();
        const cur = data.current;
        const code = Number(cur.weather_code);
        const info = WEATHER_CODES.find(c => code <= c[0]) || WEATHER_CODES[WEATHER_CODES.length - 1];
        weatherCache[key] = {
            loading: false,
            time: Date.now(),
            temp: `${Math.round(cur.temperature_2m)}°${isFahrenheit(w) ? 'F' : 'C'}`,
            es: info[1],
            en: info[2],
            icon: info[3],
            days: (data.daily && data.daily.time || []).map((t, i) => ({
                date: t, code: Number(data.daily.weather_code[i]),
                max: Math.round(data.daily.temperature_2m_max[i]), min: Math.round(data.daily.temperature_2m_min[i]),
                rise: data.daily.sunrise && data.daily.sunrise[i], set: data.daily.sunset && data.daily.sunset[i],
                uv: data.daily.uv_index_max && data.daily.uv_index_max[i], pop: data.daily.precipitation_probability_max && data.daily.precipitation_probability_max[i]
            })),
            // The rest of "now" and the next hours, for the weather widgets of the pack (pack.js).
            now: { t: cur.temperature_2m, feels: cur.apparent_temperature, hum: cur.relative_humidity_2m, wind: cur.wind_speed_10m,
                dir: cur.wind_direction_10m, uv: cur.uv_index, day: !!cur.is_day, rain: cur.precipitation, code },
            hours: (data.hourly && data.hourly.time || []).map((t, i) => ({ t, temp: data.hourly.temperature_2m[i], pop: data.hourly.precipitation_probability[i], code: data.hourly.weather_code[i] })),
            lat: coords.lat, lon: coords.lon, unit: isFahrenheit(w) ? 'F' : 'C'
        };
    } catch (err) {
        // Keep the last good value if there is one; retry after a short delay.
        const prev = weatherCache[key] || {};
        weatherCache[key] = { ...prev, loading: false, time: Date.now() - WEATHER_TTL_MS + 60 * 1000, failed: !prev.temp };
    }
    applyWeatherToDom();
}

function weatherText(w) {
    const wx = getWeather(w);
    const lang = (w.Language || 'es').toLowerCase() === 'en' ? 'en' : 'es';
    return {
        temp: wx.temp || '--°',
        desc: wx.temp ? wx[lang] : (wx.failed ? (lang === 'en' ? 'No weather data' : 'Sin datos del clima') : (lang === 'en' ? 'Loading…' : 'Cargando…')),
        icon: SVGS[wx.icon] || SVGS.sun
    };
}

function applyWeatherToDom() {
    document.querySelectorAll('.widget-pills').forEach(el => {
        const w = el.widgetData || {};
        const t = weatherText(w);
        const city = w.CityName && w.CityName !== 'Local' ? w.CityName : '';
        const tempEl = el.querySelector('.pills-temp');
        const iconEl = el.querySelector('.pills-weather-icon');
        if (tempEl) tempEl.textContent = pillsWeatherText(w, t, city);
        if (iconEl) iconEl.innerHTML = t.icon;
    });
    document.querySelectorAll('.widget-editorial-todayis').forEach(el => {
        const w = el.widgetData || {};
        const t = weatherText(w);
        const subEl = el.querySelector('.todayis-sub');
        if (subEl) subEl.textContent = `${t.desc.toUpperCase()} • ${t.temp}`;
    });
}

setInterval(applyWeatherToDom, 60 * 1000);

function buildEditorialTodayIsHTML(w) {
    const now = new Date();
    const is24h = w.Is24Hour !== false;
    let hours = now.getHours();
    if (!is24h) {
        hours = hours % 12;
        hours = hours ? hours : 12;
    }
    const hh = String(hours).padStart(2, '0');
    const mm = String(now.getMinutes()).padStart(2, '0');
    const dayStr = formatDayString(w, now);
    const dayCap = dayStr.charAt(0).toUpperCase() + dayStr.slice(1);
    const wx = weatherText(w);
    const prefix = (w.Language || 'es').toLowerCase() === 'en' ? 'Today is' : 'Hoy es';

    return `
        <div class="todayis-time-row">
            <span class="todayis-time-text">${hh}:${mm}</span>
        </div>
        <div class="todayis-prefix">${prefix}</div>
        <div class="todayis-day">${dayCap}</div>
        <div class="todayis-sub">${wx.desc.toUpperCase()} • ${wx.temp}</div>
    `;
}

function buildDockHTML(w) {
    return `
        <div class="dock-btn" title="Consola" data-app="terminal">${SVGS.terminal}</div>
        <div class="dock-btn" title="Navegador Web" data-app="browser">${SVGS.browser}</div>
        <div class="dock-btn" title="Editor de Código" data-app="code">${SVGS.code}</div>
        <div class="dock-btn" title="Música" data-app="music">${SVGS.music}</div>
        <div class="dock-btn" title="Configuración" data-app="settings">${SVGS.settings}</div>
    `;
}

function buildPillsHTML(w) {
    const now = new Date();
    const timeStr = formatTimeString(w, now);
    const wx = weatherText(w);
    const city = w.CityName && w.CityName !== 'Local' ? w.CityName : '';

    // Same layout as the app preview: a weather capsule with a round icon badge, and a time | date capsule below.
    return `
        <div class="pills-row">
            <div class="pill pills-temp">${pillsWeatherText(w, wx, city)}</div>
            <div class="pill-badge pills-weather-icon">${wx.icon}</div>
        </div>
        <div class="pill"><span class="pills-time">${timeStr}</span><span class="pills-sep">|</span><span class="pills-date">${pillsDateString(w, now)}</span></div>
    `;
}

function pillsWeatherText(w, wx, city) {
    return wx.temp === '--°' ? wx.desc : `${wx.temp} · ${city || wx.desc}`;
}

function pillsDateString(w, now) {
    const lang = (w.Language || 'es').toLowerCase() === 'en' ? 'en-US' : 'es-ES';
    const month = now.toLocaleDateString(lang, { month: 'short' }).replace('.', '');
    return `${formatDayString(w, now)} ${now.getDate()}, ${month}`;
}

function calculateFolderLayout(count) {
    if (count <= 1) return { cols: 1 };
    if (count === 2) return { cols: 2 };
    if (count === 3) return { cols: 3 };
    if (count === 4) return { cols: 2 };
    if (count <= 6) return { cols: 3 };
    if (count <= 8) return { cols: 4 };
    if (count === 9) return { cols: 3 };
    return { cols: 4 };
}

// 5. Desktop App Folder / Adaptive App Launcher (High-End Authentic Desktop Launcher)
function renderFolderWidget(el, w) {
    try {
        const title = w.FolderTitle || 'Aplicaciones';
        // Until the user picks theirs: apps every Windows has.
        const defaultApps = [
            { Name: 'Archivos', ExePath: 'explorer.exe' },
            { Name: 'Edge', ExePath: 'msedge.exe' },
            { Name: 'Ajustes', ExePath: 'ms-settings:' },
            { Name: 'Terminal', ExePath: 'wt.exe' },
            { Name: 'Calculadora', ExePath: 'calc.exe' },
            { Name: 'Notas', ExePath: 'notepad.exe' }
        ];

        const apps = (w.FolderApps && w.FolderApps.length > 0) ? w.FolderApps : defaultApps;
        const layout = calculateFolderLayout(apps.length);

        let gridHTML = '';
        apps.forEach(app => {
            const exe = app.ExePath || app.Name;
            let iconHTML = '';
            if (app.IconBase64 && app.IconBase64.length > 50) {
                iconHTML = `<img class="folder-app-img" src="${app.IconBase64}" alt="${escapeQuotes(app.Name)}" draggable="false" />`;
            } else if (app.IconPath && (app.IconPath.startsWith('http') || app.IconPath.startsWith('data:'))) {
                iconHTML = `<img class="folder-app-img" src="${app.IconPath}" alt="${escapeQuotes(app.Name)}" draggable="false" />`;
            } else {
                iconHTML = getAppSvg(app.Name, app.ExePath);
            }

            gridHTML += `
                <div class="folder-app" data-app="${escapeQuotes(exe)}" title="${escapeQuotes(app.Name)}">
                    <div class="folder-app-icon-wrap">
                        ${iconHTML}
                    </div>
                    <span class="folder-app-label">${escapeQuotes(app.Name)}</span>
                </div>
            `;
        });

        const isGlass = (w.VisualTheme || '').toLowerCase().includes('glass');
        const innerContent = `
            <div class="folder-header">
                <div class="folder-title">${escapeQuotes(title)}</div>
                <div class="folder-edit-btn" data-action="edit_folder" title="Elegir las apps"><svg viewBox="0 0 16 16" width="14" height="14"><circle cx="3.5" cy="8" r="1.4" fill="currentColor"/><circle cx="8" cy="8" r="1.4" fill="currentColor"/><circle cx="12.5" cy="8" r="1.4" fill="currentColor"/></svg></div>
            </div>
            <div class="folder-grid" style="grid-template-columns: repeat(${layout.cols}, 1fr);">
                ${gridHTML}
            </div>
        `;

        if (isGlass) {
            el.innerHTML = `
                <div class="glass-caustic-layer"></div>
                <div class="glass-specular-highlight"></div>
                <div class="glass-liquid-droplet-rim"></div>
                <div class="glass-content-wrap">
                    ${innerContent}
                </div>
            `;
        } else {
            el.innerHTML = `
                <div class="glass-content-wrap">
                    ${innerContent}
                </div>
            `;
        }
    } catch (err) {
        console.error("Error rendering folder widget:", err);
        el.innerHTML = `<div style="padding: 12px; color: #fff; font-size: 12px;">📁 ${escapeQuotes(w.FolderTitle || 'Apps')}</div>`;
    }
}

function escapeQuotes(str) {
    return (str || '').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}

function buildSystemHTML(w) {
    const cpu = Math.floor(18 + Math.random() * 8);
    const ram = Math.floor(45 + Math.random() * 6);

    return `
        <div class="system-title">Rendimiento</div>
        <div class="system-stat">
            <div class="system-stat-head"><span>CPU</span><span>${cpu}%</span></div>
            <div class="system-bar-bg"><div class="system-bar-fill" style="width: ${cpu}%;"></div></div>
        </div>
        <div class="system-stat">
            <div class="system-stat-head"><span>RAM</span><span>${ram}%</span></div>
            <div class="system-bar-bg"><div class="system-bar-fill" style="width: ${ram}%;"></div></div>
        </div>
    `;
}

function buildBatteryHTML(w) {
    return `
        <div class="battery-icon-wrap">${SVGS.battery}</div>
        <div class="battery-info">
            <div class="battery-pct">94%</div>
            <div class="battery-status">Batería Óptima</div>
        </div>
    `;
}

function updateClocks() {
    const now = new Date();

    document.querySelectorAll('.widget-clock').forEach(el => {
        const w = el.widgetData || {};
        const timeEl = el.querySelector('.clock-time');
        const dayEl = el.querySelector('.clock-day');
        const dateEl = el.querySelector('.clock-date');

        if (timeEl) timeEl.textContent = formatTimeString(w, now);
        if (dayEl) dayEl.textContent = formatDayString(w, now);
        if (dateEl) dateEl.textContent = formatDateString(w, now);
    });

    document.querySelectorAll('.widget-pills').forEach(el => {
        const w = el.widgetData || {};
        const timeEl = el.querySelector('.pills-time');
        if (timeEl) timeEl.textContent = formatTimeString(w, now);
        const dateEl = el.querySelector('.pills-date');
        if (dateEl) dateEl.textContent = pillsDateString(w, now);
    });

    document.querySelectorAll('.widget-dualbar').forEach(el => {
        const w = el.widgetData || {};
        let hours = now.getHours();
        if (w.Is24Hour === false) {
            hours = hours % 12;
            hours = hours ? hours : 12;
        }
        const hh = String(hours).padStart(2, '0');
        const mm = String(now.getMinutes()).padStart(2, '0');

        const nums = el.querySelectorAll('.dualbar-num');
        if (nums.length >= 2) {
            nums[0].textContent = hh;
            nums[1].textContent = mm;
        }
    });

    document.querySelectorAll('.widget-editorial-todayis').forEach(el => {
        const w = el.widgetData || {};
        let hours = now.getHours();
        if (w.Is24Hour === false) {
            hours = hours % 12;
            hours = hours ? hours : 12;
        }
        const hh = String(hours).padStart(2, '0');
        const mm = String(now.getMinutes()).padStart(2, '0');
        const dayStr = formatDayString(w, now);
        const dayCap = dayStr.charAt(0).toUpperCase() + dayStr.slice(1);

        const timeEl = el.querySelector('.todayis-time-text');
        if (timeEl) timeEl.textContent = `${hh}:${mm}`;
        const dayEl = el.querySelector('.todayis-day');
        if (dayEl) dayEl.textContent = dayCap;
    });
}

// 6. Right-Click Context Menu
function onGlobalContextMenu(e) {
    const widgetEl = e.target.closest('.widget');
    if (!widgetEl) {
        hideContextMenu();
        return;
    }

    const wData = widgetEl.widgetData || activeWidgets.find(w => w.Id === (widgetEl.id || '').replace('widget-', ''));
    if (!wData) {
        hideContextMenu();
        return;
    }

    e.preventDefault();
    e.stopPropagation();

    showContextMenu(wData, e.clientX, e.clientY);
}

// Windows 11 style (like right-clicking a desktop shortcut): a row of quick icons, then items; options with
// choices open a submenu. Every change applies and saves right away (save_widget_config), no editor needed.
const WCM_THEMES = [
    ['Minimalista / Sencillo', t => !/glass|plano|flat|letras|tinta/.test(t)],
    ['Tinta oscura (fondos claros)', t => t.includes('tinta')],
    ['Liquid Glass (iOS 27)', t => t.includes('glass') && !t.includes('letras')],
    ['Letras Liquid Glass', t => t.includes('letras') && !t.includes('invert')],
    ['Letras Invertidas', t => t.includes('letras') && t.includes('invert')],
    ['Plano Moderno', t => t.includes('plano') || t.includes('flat')]
];

function applyWidgetPatch(id, patch) {
    const w = activeWidgets.find(item => item.Id === id);
    if (!w) return;
    Object.assign(w, patch);
    if (window.chrome && window.chrome.webview)
        window.chrome.webview.postMessage(JSON.stringify({ action: 'save_widget_config', widget: w }));
    updateSingleWidget(w);
}

function showContextMenu(w, clientX, clientY) {
    if (!contextMenu) return;

    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({ action: 'context_menu_open' }));
    }

    const id = w.Id;
    const theme = (w.VisualTheme || '').toLowerCase();
    const scale = w.Scale || 1.0;
    const opacity = w.Opacity !== undefined ? w.Opacity : 1.0;
    const lower = (w.Id || '').toLowerCase();
    const isClock = w.Category === 'Relojes' || w.Category === 'Tipografía' || lower.includes('clock');
    const isWeather = w.Category === 'Clima' || lower.includes('weather');
    const near = (a, b) => Math.abs(a - b) < 0.03;

    const glyph = g => `<span class="wcm-ico">${g}</span>`;
    const choice = (text, on, patch) => ({ g: on ? '\uE73E' : '', text, act: () => applyWidgetPatch(id, patch) });

    const groups = [[
        { g: '\uE790', text: 'Tema', sub: WCM_THEMES.map(([name, test]) => choice(name, test(theme), { VisualTheme: name })) },
        {
            g: '\uE740', text: 'Tamaño', sub: [[0.4, 'Mini'], [0.6, 'Pequeño'], [0.85, 'Compacto'], [1.0, 'Normal'], [1.25, 'Grande'], [1.5, 'Muy grande']]
                .map(([v, n]) => choice(`${n} (${Math.round(v * 100)}%)`, near(scale, v), { Scale: v }))
        },
        { g: '\uE7B3', text: 'Opacidad', sub: [1.0, 0.85, 0.7, 0.5].map(v => choice(`${Math.round(v * 100)}%`, near(opacity, v), { Opacity: v })) },
        {
            g: '\uE7AD', text: 'Girar', sub: [[0, 'Recto (0°)'], [15, '15°'], [-15, '-15°'], [45, '45°'], [-45, '-45°'], [90, '90°'], [-90, '-90°'], [180, '180°']]
                .map(([v, n]) => choice(n, Math.round(Number(w.Rotation) || 0) === v, { Rotation: v }))
        },
        { g: '\uE7C2', text: 'Colocar', sub: PLACES.map(([key, name]) => ({ g: '', text: name, act: () => placeWidget(id, key) })) }
    ]];
    const own = [];
    if (isClock) {
        own.push(choice('Formato de 24 horas', w.Is24Hour !== false, { Is24Hour: w.Is24Hour === false }));
        own.push(choice('Mostrar segundos', w.ShowSeconds === true, { ShowSeconds: w.ShowSeconds !== true }));
    }
    if (isClock || isWeather) {
        const en = (w.Language || 'es').toLowerCase() === 'en';
        own.push({ g: '\uE774', text: 'Idioma', sub: [choice('Español', !en, { Language: 'es' }), choice('English', en, { Language: 'en' })] });
    }
    if (isWeather) {
        const f = (w.TemperatureUnit || '').toUpperCase() === 'F';
        own.push({ g: '\uE9CA', text: 'Temperatura', sub: [choice('Celsius (°C)', !f, { TemperatureUnit: 'C' }), choice('Fahrenheit (°F)', f, { TemperatureUnit: 'F' })] });
    }
    if (lower.includes('topviz')) {
        const len = Number(w.VizLength) || 1200, rot = Math.round(Number(w.Rotation) || 0);
        own.push({ g: '', text: 'Largo', sub: [300, 500, 700, 900, 1200, 1600].map(v => choice(`${v} px`, len === v, { VizLength: v })) });
        // The bars hang from the top; turning the widget makes them hang from another edge.
        own.push({ g: '', text: 'Borde', sub: [[0, 'Arriba'], [180, 'Abajo'], [-90, 'Izquierda (vertical)'], [90, 'Derecha (vertical)']]
            .map(([v, n]) => choice(n, rot === v, { Rotation: v })) });
    }
    if (own.length) groups.push(own);
    groups.push([{ g: '\uE713', text: 'Más opciones…', act: () => openWidgetEditor(id) }]);

    contextMenu.innerHTML = '';
    const top = document.createElement('div');
    top.className = 'wcm-top';
    for (const [g, title, act, cls] of [
        ['\uE713', 'Personalizar', () => openWidgetEditor(id)],
        [w.IsLocked ? '\uE785' : '\uE72E', w.IsLocked ? 'Desbloquear' : 'Bloquear', () => {
            onContextAction('toggle_lock', id);
            if (!w.IsLocked) showToast('Widget bloqueado: los clics pasan a lo que hay debajo. Mantén Alt para moverlo o desbloquearlo.');
        }],
        ['\uE74D', 'Quitar del escritorio', () => onContextAction('remove_widget', id), 'danger']]) {
        const b = document.createElement('button');
        b.className = 'wcm-quick ' + (cls || '');
        b.title = title;
        b.setAttribute('aria-label', title);
        b.innerHTML = glyph(g);
        b.onclick = () => { hideContextMenu(); act(); };
        top.append(b);
    }
    const head = document.createElement('div');
    head.className = 'wcm-head';
    head.textContent = w.Name || 'Widget';
    contextMenu.append(top, head);

    const build = (host, entries) => {
        for (const e of entries) {
            const row = document.createElement('div');
            row.className = 'menu-item';
            row.innerHTML = `${glyph(e.g || '')}<span class="wcm-text"></span>${e.sub ? '<span class="wcm-ico wcm-chev">\uE76C</span>' : ''}`;
            row.querySelector('.wcm-text').textContent = e.text;
            if (e.sub) {
                const sub = document.createElement('div');
                sub.className = 'wcm-sub hidden';
                build(sub, e.sub);
                row.append(sub);
                const open = () => {
                    contextMenu.querySelectorAll('.wcm-sub').forEach(s => s !== sub && s.classList.add('hidden'));
                    sub.classList.remove('hidden', 'left');
                    sub.style.top = '';
                    if (sub.getBoundingClientRect().right > window.innerWidth - 8) sub.classList.add('left');
                    const over = sub.getBoundingClientRect().bottom - (window.innerHeight - 8);
                    if (over > 0) sub.style.top = `${-4 - over}px`;
                    notifyHitRegions();
                };
                row.onmouseenter = open;
                row.onclick = ev => { ev.stopPropagation(); open(); };
            } else {
                if (host === contextMenu)
                    row.onmouseenter = () => contextMenu.querySelectorAll('.wcm-sub').forEach(s => s.classList.add('hidden'));
                row.onclick = ev => { ev.stopPropagation(); hideContextMenu(); e.act(); };
            }
            host.append(row);
        }
    };
    groups.forEach((g, i) => {
        if (i) contextMenu.append(Object.assign(document.createElement('div'), { className: 'menu-divider' }));
        build(contextMenu, g);
    });

    contextMenu.classList.remove('hidden');
    document.body.style.pointerEvents = 'auto';

    const mr = contextMenu.getBoundingClientRect();
    const maxX = window.innerWidth - mr.width - 12;
    const maxY = window.innerHeight - mr.height - 12;

    contextMenu.style.left = `${Math.max(8, Math.min(clientX, maxX))}px`;
    contextMenu.style.top = `${Math.max(8, Math.min(clientY, maxY))}px`;

    notifyHitRegions();
}

function hideContextMenu() {
    if (contextMenu && !contextMenu.classList.contains('hidden')) {
        contextMenu.classList.add('hidden');
        document.body.style.pointerEvents = 'none';
        if (window.chrome && window.chrome.webview) {
            window.chrome.webview.postMessage(JSON.stringify({ action: 'context_menu_close' }));
        }
        notifyHitRegions();
    }
}

function onGlobalMouseDown(e) {
    if (contextMenu && !contextMenu.classList.contains('hidden')) {
        if (!e.target.closest('#widget-context-menu')) {
            hideContextMenu();
        }
    }
}

function onContextAction(action, id, param) {
    hideContextMenu();

    if (action === 'open_editor') {
        openWidgetEditor(id);
        return;
    }

    if (!window.chrome || !window.chrome.webview) return;

    if (action === 'toggle_lock') {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'toggle_lock',
            id: id
        }));
    } else if (action === 'change_theme') {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'change_theme',
            id: id,
            theme: param
        }));
    } else if (action === 'change_scale') {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'change_scale',
            id: id,
            scale: param
        }));
    } else if (action === 'remove_widget') {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'remove_widget',
            id: id
        }));
    }
}

// 7. Bulletproof Pointer-Based Drag & Drop with Click Discrimination
function attachDragEvents(el) {
    let pointerDown = false;
    let startX = 0, startY = 0;
    let initialLeft = 0, initialTop = 0;
    let moved = false;
    let clickedTarget = null;
    let capturedPointerId = null;

    el.addEventListener('pointerdown', e => {
        if (e.button !== 0) return; // Left mouse button only
        if (el.widgetData && el.widgetData.IsLocked) return;
        if (e.target.closest('input, textarea, select, .no-drag, [data-pk]')) return; // typing, sliders and pack buttons, not dragging

        clickedTarget = e.target.closest('.dock-btn, .folder-app, .folder-edit-btn, .modal-close-btn, button, input');

        pointerDown = true;
        moved = false;
        startX = e.clientX;
        startY = e.clientY;

        const rect = el.getBoundingClientRect();
        initialLeft = !isNaN(parseFloat(el.style.left)) ? parseFloat(el.style.left) : rect.left;
        initialTop = !isNaN(parseFloat(el.style.top)) ? parseFloat(el.style.top) : rect.top;

        capturedPointerId = e.pointerId;
        try {
            el.setPointerCapture(e.pointerId);
        } catch { }

        const onPointerMove = moveEvent => {
            if (!pointerDown) return;
            const dx = moveEvent.clientX - startX;
            const dy = moveEvent.clientY - startY;

            if (!moved && (Math.abs(dx) > 3 || Math.abs(dy) > 3)) {
                moved = true;
                el.classList.add('dragging');
                document.body.style.pointerEvents = 'auto';
                if (window.chrome && window.chrome.webview) {
                    window.chrome.webview.postMessage(JSON.stringify({ action: 'drag_start' }));
                }
            }

            if (moved) {
                const p = snapDrag(el, initialLeft + dx, initialTop + dy, moveEvent.ctrlKey);
                el.style.left = `${p.left}px`;
                el.style.top = `${p.top}px`;
            }
        };

        const onPointerUp = upEvent => {
            window.removeEventListener('pointermove', onPointerMove);
            window.removeEventListener('pointerup', onPointerUp);
            window.removeEventListener('pointercancel', onPointerUp);
            document.body.style.pointerEvents = 'none';

            try {
                if (capturedPointerId !== null) {
                    el.releasePointerCapture(capturedPointerId);
                }
            } catch { }

            if (!pointerDown) return;
            pointerDown = false;

            if (moved) {
                // Suppress click on child buttons if we were dragging
                const suppressClick = (clickEvt) => {
                    clickEvt.stopImmediatePropagation();
                    clickEvt.preventDefault();
                };
                window.addEventListener('click', suppressClick, { capture: true, once: true });
                setTimeout(() => window.removeEventListener('click', suppressClick, { capture: true }), 100);

                el.classList.remove('dragging');
                hideGuides();
                const finalX = Math.round(parseFloat(el.style.left) || 0);
                const finalY = Math.round(parseFloat(el.style.top) || 0);

                if (el.widgetData) {
                    el.widgetData.PosX = finalX;
                    el.widgetData.PosY = finalY;

                    if (window.chrome && window.chrome.webview) {
                        window.chrome.webview.postMessage(JSON.stringify({
                            action: 'update_position',
                            id: el.widgetData.Id,
                            x: finalX,
                            y: finalY
                        }));
                    }
                }
                if (window.chrome && window.chrome.webview) {
                    window.chrome.webview.postMessage(JSON.stringify({
                        action: 'drag_end',
                        rects: getWidgetHitRects()
                    }));
                }
                requestAnimationFrame(notifyHitRegions);
            } else {
                // Clean Click without Dragging
                if (clickedTarget) {
                    const appCmd = clickedTarget.getAttribute('data-app');
                    const action = clickedTarget.getAttribute('data-action');
                    if (action === 'edit_folder') {
                        openWidgetEditor(el.widgetData?.Id);
                    } else if (action && widgetActions[action]) {
                        widgetActions[action](el);
                    } else if (appCmd) {
                        launchCustomApp(appCmd);
                    }
                }
            }
            moved = false;
            clickedTarget = null;
            capturedPointerId = null;
        };

        window.addEventListener('pointermove', onPointerMove);
        window.addEventListener('pointerup', onPointerUp);
        window.addEventListener('pointercancel', onPointerUp);
    });
}

// 8. Application Launchers
function launchCustomApp(target) {
    if (!target) return;
    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({ action: 'launch_app', app: target }));
    }
}

// 9. Floating Liquid Glass Quick-Editor Modal
let currentEditingWidgetId = null;

function previewGlassBlur(pct) {
    if (!currentEditingWidgetId) return;
    const el = document.getElementById(`widget-${currentEditingWidgetId}`);
    if (el) {
        const dummy = { VisualTheme: 'Liquid Glass', GlassBlur: Number(pct) };
        applyWidgetBlurStyle(el, dummy);
    }
}

function openWidgetEditor(widgetId) {
    const w = activeWidgets.find(item => item.Id === widgetId);
    if (!w || !editorModal) return;

    currentEditingWidgetId = widgetId;
    hideContextMenu();

    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({ action: 'context_menu_open' }));
    }

    const isFolder = (w.Id || '').toLowerCase().includes('folder') || w.IsFolderWidget;
    const currentTheme = w.VisualTheme || 'Liquid Glass';
    const currentScale = Math.round((w.Scale || 1.0) * 100);
    const currentRotation = Math.round(Number(w.Rotation) || 0);
    const currentOpacity = Math.round((w.Opacity !== undefined ? w.Opacity : 0.98) * 100);
    const currentBlur = (w.GlassBlur !== undefined && !isNaN(w.GlassBlur)) ? Number(w.GlassBlur) : 50;
    const isGlassTheme = currentTheme.toLowerCase().includes('glass') || (w.Id || '').toLowerCase().includes('liquidglass');

    const defaultApps = [
        { Name: 'Chrome', ExePath: 'chrome.exe' },
        { Name: 'Edge', ExePath: 'msedge.exe' },
        { Name: 'Archivos', ExePath: 'explorer.exe' },
        { Name: 'Terminal', ExePath: 'wt.exe' },
        { Name: 'Código', ExePath: 'code' },
        { Name: 'Música', ExePath: 'spotify.exe' },
        { Name: 'Ajustes', ExePath: 'ms-settings:' },
        { Name: 'Calculadora', ExePath: 'calc.exe' },
        { Name: 'Notas', ExePath: 'notepad.exe' }
    ];

    const apps = (w.FolderApps && w.FolderApps.length > 0) ? w.FolderApps : defaultApps;

    let folderAppsEditorHTML = '';
    if (isFolder) {
        let rowsHTML = '';
        apps.forEach((app, idx) => {
            let iconEl = '';
            if (app.IconBase64) {
                iconEl = `<img src="${app.IconBase64}" style="width:22px;height:22px;object-fit:contain;" />`;
            } else {
                iconEl = getAppSvg(app.Name, app.ExePath);
            }
            rowsHTML += `
                <div class="modal-app-row">
                    <div class="modal-app-icon">${iconEl}</div>
                    <input class="modal-app-name-input" type="text" id="edit-app-name-${idx}" value="${escapeQuotes(app.Name)}" placeholder="Nombre">
                    <input class="modal-app-path-input" type="text" id="edit-app-path-${idx}" value="${escapeQuotes(app.ExePath)}" placeholder="Ruta o ejecutable">
                </div>
            `;
        });

        folderAppsEditorHTML = `
            <div class="modal-section">
                <label class="modal-label">Título de la Carpeta</label>
                <input class="modal-input" type="text" id="edit-folder-title" value="${escapeQuotes(w.FolderTitle || 'Aplicaciones')}">
            </div>
            <div class="modal-section">
                <label class="modal-label">Accesos Directos de la Carpeta (${apps.length})</label>
                <div class="modal-apps-list">
                    ${rowsHTML}
                </div>
            </div>
        `;
    }

    editorModal.innerHTML = `
        <div class="modal-header">
            <div class="modal-title">Personalizar ${w.Name || 'Widget'}</div>
            <div class="modal-close-btn" onclick="closeWidgetEditor()">✕</div>
        </div>

        ${folderAppsEditorHTML}

        <div class="modal-section">
            <label class="modal-label">Tema Visual</label>
            <div class="modal-btn-group">
                <button type="button" class="modal-theme-btn ${currentTheme.includes('Minimal') ? 'active' : ''}" onclick="selectModalTheme('Minimal')">Flotante Puro</button>
                <button type="button" class="modal-theme-btn ${currentTheme.includes('Glass') ? 'active' : ''}" onclick="selectModalTheme('Liquid Glass')">Liquid Glass</button>
            </div>
            <input type="hidden" id="edit-widget-theme" value="${currentTheme}">
        </div>

        <div class="modal-section" id="modal-sec-glassblur" style="display: ${isGlassTheme ? 'block' : 'none'};">
            <label class="modal-label">Desenfoque de Fondo Liquid Glass</label>
            <div class="modal-slider-row">
                <input type="range" id="edit-widget-blur" min="1" max="100" value="${currentBlur}" oninput="document.getElementById('val-widget-blur').innerText = this.value + '%'; previewGlassBlur(this.value)">
                <span class="modal-slider-val" id="val-widget-blur">${currentBlur}%</span>
            </div>
            <span style="font-size: 11px; color: rgba(255, 255, 255, 0.6); display: block; margin-top: 4px;">Ajusta la intensidad del desenfoque y refracción óptica (1% al 100%, 50% por defecto).</span>
        </div>

        <div class="modal-section">
            <label class="modal-label">Escala / Tamaño</label>
            <div class="modal-slider-row">
                <input type="range" id="edit-widget-scale" min="20" max="200" value="${currentScale}" oninput="document.getElementById('val-widget-scale').innerText = this.value + '%'">
                <span class="modal-slider-val" id="val-widget-scale">${currentScale}%</span>
            </div>
        </div>

        <div class="modal-section">
            <label class="modal-label">Giro</label>
            <div class="modal-slider-row">
                <input type="range" id="edit-widget-rotation" min="-180" max="180" step="1" value="${currentRotation}" oninput="document.getElementById('val-widget-rotation').innerText = this.value + '°'">
                <span class="modal-slider-val" id="val-widget-rotation">${currentRotation}°</span>
            </div>
        </div>

        <div class="modal-section">
            <label class="modal-label">Opacidad</label>
            <div class="modal-slider-row">
                <input type="range" id="edit-widget-opacity" min="30" max="100" value="${currentOpacity}" oninput="document.getElementById('val-widget-opacity').innerText = this.value + '%'">
                <span class="modal-slider-val" id="val-widget-opacity">${currentOpacity}%</span>
            </div>
        </div>

        <div class="modal-actions">
            <button type="button" class="modal-btn-secondary" onclick="closeWidgetEditor()">Cancelar</button>
            <button type="button" class="modal-btn-primary" onclick="saveWidgetEditor('${w.Id}')">Guardar Cambios</button>
        </div>
    `;

    editorModal.classList.remove('hidden');
    document.body.style.pointerEvents = 'auto';
    notifyHitRegions();
}

function selectModalTheme(theme) {
    const input = document.getElementById('edit-widget-theme');
    if (input) input.value = theme;
    document.querySelectorAll('.modal-theme-btn').forEach(btn => {
        btn.classList.toggle('active', btn.innerText.includes(theme.replace('Liquid Glass', 'Liquid')));
    });
    const blurSec = document.getElementById('modal-sec-glassblur');
    if (blurSec) {
        blurSec.style.display = theme.toLowerCase().includes('glass') ? 'block' : 'none';
    }
}

function closeWidgetEditor() {
    if (editorModal) {
        editorModal.classList.add('hidden');
        document.body.style.pointerEvents = 'none';
        if (window.chrome && window.chrome.webview) {
            window.chrome.webview.postMessage(JSON.stringify({ action: 'context_menu_close' }));
        }
        notifyHitRegions();
    }
}

function saveWidgetEditor(widgetId) {
    const w = activeWidgets.find(item => item.Id === widgetId);
    if (!w) return;

    const themeInput = document.getElementById('edit-widget-theme');
    const scaleInput = document.getElementById('edit-widget-scale');
    const opacityInput = document.getElementById('edit-widget-opacity');
    const blurInput = document.getElementById('edit-widget-blur');
    const folderTitleInput = document.getElementById('edit-folder-title');

    if (themeInput) w.VisualTheme = themeInput.value;
    if (scaleInput) w.Scale = parseFloat(scaleInput.value) / 100;
    const rotationInput = document.getElementById('edit-widget-rotation');
    if (rotationInput) w.Rotation = parseInt(rotationInput.value, 10) || 0;
    if (opacityInput) w.Opacity = parseFloat(opacityInput.value) / 100;
    if (blurInput) w.GlassBlur = parseInt(blurInput.value, 10) || 50;

    const isFolder = (w.Id || '').toLowerCase().includes('folder') || w.IsFolderWidget;
    if (isFolder) {
        if (folderTitleInput) w.FolderTitle = folderTitleInput.value;

        const updatedApps = [];
        const count = (w.FolderApps && w.FolderApps.length > 0) ? w.FolderApps.length : 9;
        for (let i = 0; i < count; i++) {
            const nameEl = document.getElementById(`edit-app-name-${i}`);
            const pathEl = document.getElementById(`edit-app-path-${i}`);
            if (nameEl && pathEl) {
                const name = nameEl.value.trim();
                const path = pathEl.value.trim();
                if (name || path) {
                    const old = (w.FolderApps || [])[i];
                    const iconB64 = (old && old.ExePath === path) ? old.IconBase64 : '';
                    updatedApps.push({
                        Name: name || `App ${i + 1}`,
                        ExePath: path || 'explorer.exe',
                        IconBase64: iconB64
                    });
                }
            }
        }
        w.FolderApps = updatedApps;
    }

    // Post to C# to save permanently to desktop_widgets.json
    if (window.chrome && window.chrome.webview) {
        window.chrome.webview.postMessage(JSON.stringify({
            action: 'save_widget_config',
            widget: w
        }));
    }

    // Update in local canvas immediately
    updateSingleWidget(w);
    closeWidgetEditor();
}

init();


// ---------- Liquid Glass theme: real lens glass over the wallpaper (shared macos.wallpaperly/liquidglass.js) ----------
// Widgets are created and restyled all the time: follow the theme classes instead of hooking every render path.
(function () {
    if (!window.LiquidGlass) return;
    const GLASS = '.widget.theme-liquid-glass, .widget.theme-glass, .tb-island.liquid-glass, .dock-btn';
    const sync = () => {
        document.querySelectorAll(GLASS).forEach(el => LiquidGlass.attach(el, { wallpaper: true }));
        document.querySelectorAll('.lg-host').forEach(el => { if (!el.matches(GLASS)) LiquidGlass.detach(el); });
    };
    let queued = false;
    new MutationObserver(() => {
        if (queued) return;
        queued = true;
        requestAnimationFrame(() => { queued = false; sync(); });
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });
    sync();

    // Tell the host where the glass widgets are (it captures what is behind them, live): only when it changes.
    let lastRects = '';
    setInterval(() => {
        const rects = JSON.stringify(LiquidGlass.glassRects());
        if (rects === lastRects) return;
        lastRects = rects;
        window.chrome?.webview?.postMessage(JSON.stringify({ action: 'glass_rects', rects: JSON.parse(rects) }));
    }, 400);
})();


// ---------- Typographic widgets (no box): spaced weekday, greeting, music, weather orb, recycle bin ----------
// Their text is bound with data-bind and refreshed by updateBindings, every second and on every render.

const isEn = w => (w.Language || 'es').toLowerCase() === 'en';
let liveData = { media: null, bin: null };

function greetingParts(w, now) {
    const h = now.getHours();
    if (isEn(w)) return h < 12 ? ['GOOD', 'MORNING'] : h < 19 ? ['GOOD', 'AFTERNOON'] : ['GOOD', 'EVENING'];
    return h < 12 ? ['BUENOS', 'DÍAS'] : h < 19 ? ['BUENAS', 'TARDES'] : ['BUENAS', 'NOCHES'];
}

function formatSeconds(sec) {
    sec = Math.max(0, Math.round(sec || 0));
    return `${String(Math.floor(sec / 60)).padStart(2, '0')}:${String(sec % 60).padStart(2, '0')}`;
}

function bindValue(w, kind, now) {
    const lang = isEn(w) ? 'en-US' : 'es-ES';
    const m = liveData.media, b = liveData.bin;
    switch (kind) {
        case 'time': return formatTimeString(w, now);
        case 'time-dash': return `- ${formatTimeString(w, now)} -`;
        case 'weekday': return now.toLocaleDateString(lang, { weekday: 'long' }).toUpperCase();
        case 'weekday3': return now.toLocaleDateString(lang, { weekday: 'short' }).replace('.', '').toUpperCase().slice(0, 3);
        case 'date-long': return `${now.getDate()} ${now.toLocaleDateString(lang, { month: 'long' }).toUpperCase()}, ${now.getFullYear()}.`;
        case 'date-short': return `${String(now.getDate()).padStart(2, '0')} ${now.toLocaleDateString(lang, { month: 'long' }).toUpperCase()}`;
        case 'greet1': return greetingParts(w, now)[0];
        case 'greet2': return greetingParts(w, now)[1];
        case 'city': {
            const c = w.CityName && w.CityName !== 'Local' ? w.CityName : (isEn(w) ? 'Local' : 'Tu zona');
            return c.toUpperCase();
        }
        case 'weather': { const t = weatherText(w); return `${t.desc} ${t.temp}`.toUpperCase(); }
        case 'm-title': return m && m.Title ? m.Title.toUpperCase() : (isEn(w) ? 'NOTHING PLAYING' : 'SIN REPRODUCCIÓN');
        case 'm-artist': return m && m.Artist ? m.Artist.toUpperCase() : '';
        case 'm-pos': return m && m.Duration ? formatSeconds(m.Position) : '--:--';
        case 'm-rem': return m && m.Duration ? `-${formatSeconds(m.Duration - m.Position)}` : '--:--';
        case 'mc-month': { const m = now.toLocaleDateString(lang, { month: 'long' }); return m.charAt(0).toUpperCase() + m.slice(1); }
        case 'mc-year': return String(now.getFullYear());
        case 'sys-cpu': return liveData.sys ? `${liveData.sys.Cpu}%` : '–';
        case 'sys-ram': return liveData.sys ? `${liveData.sys.Ram}%` : '–';
        case 'sys-bat': return liveData.sys ? (liveData.sys.Battery == null ? (isEn(w) ? 'AC' : 'Red') : `${liveData.sys.Battery}%`) : '–';
        case 'bin-title': return isEn(w) ? 'RECYCLE BIN' : 'PAPELERA';
        case 'bin-count': return `${isEn(w) ? 'FILES' : 'ARCHIVOS'} ${b ? b.Count : '–'}`;
        case 'bin-size': return `${isEn(w) ? 'SIZE' : 'TAMAÑO'} ${b ? formatBytes(b.Size) : '–'}`;
    }
    return '';
}

function formatBytes(n) {
    if (!n) return '0 B';
    const u = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.min(u.length - 1, Math.floor(Math.log(n) / Math.log(1024)));
    return `${(n / Math.pow(1024, i)).toFixed(i ? 1 : 0)} ${u[i]}`;
}

function updateBindings(el) {
    const w = el.widgetData || {};
    const now = new Date();
    el.querySelectorAll('[data-bind]').forEach(n => {
        const v = bindValue(w, n.dataset.bind, now);
        if (n.textContent !== v) n.textContent = v;
    });
    const m = liveData.media;
    el.querySelectorAll('.np-fill').forEach(f => { f.style.width = `${m && m.Duration ? Math.min(100, m.Position / m.Duration * 100) : 0}%`; });
    el.querySelectorAll('.np-toggle').forEach(t => { t.innerHTML = m && m.Playing ? SVG_PAUSE : SVG_PLAY; });
    updateExtraBindings(el, w, now);
    el.querySelectorAll('.wo-cloud').forEach(c => {
        const icon = (getWeather(w).icon || 'sun');
        c.style.display = icon === 'sun' ? 'none' : '';
    });
}

setInterval(() => document.querySelectorAll('.widget').forEach(updateBindings), 1000);

let liveDataAsked = false;
function subscribeLiveData() {
    if (liveDataAsked) return;
    liveDataAsked = true;
    window.chrome?.webview?.postMessage(JSON.stringify({ action: 'live_data', on: true }));
}

const SVG_PLAY = '<svg viewBox="0 0 16 16"><path d="M5 3v10l8-5z"/></svg>';
const SVG_PAUSE = '<svg viewBox="0 0 16 16"><path d="M4.5 3h2.5v10H4.5zM9 3h2.5v10H9z"/></svg>';

function buildSpacedDayHTML(w) {
    return `
        <div class="sd-day" data-bind="weekday"></div>
        <div class="sd-date" data-bind="date-long"></div>
        <div class="sd-time" data-bind="time-dash"></div>
    `;
}

function buildGreetingHTML(w) {
    return `
        <div class="gr-line"></div>
        <div class="gr-greet"><span data-bind="greet1"></span><span data-bind="greet2"></span></div>
        <div class="gr-day" data-bind="weekday3"></div>
        <div class="gr-date" data-bind="date-short"></div>
        <div class="gr-time" data-bind="time"></div>
        <div class="gr-line"></div>
    `;
}

function buildNowPlayingHTML(w) {
    return `
        <div class="np-bar">
            <span class="np-time" data-bind="m-pos"></span>
            <div class="np-track"><div class="np-fill"><i class="np-dot"></i></div></div>
            <span class="np-time" data-bind="m-rem"></span>
        </div>
        <div class="np-artist" data-bind="m-artist"></div>
        <div class="np-title" data-bind="m-title"></div>
        <div class="np-controls">
            <button type="button" data-media="prev" title="Anterior"><svg viewBox="0 0 16 16"><path d="M8 3v10L1.5 8zm6.5 0v10L8 8z"/></svg></button>
            <button type="button" data-media="playpause" class="np-toggle" title="Reproducir / pausa">${SVG_PLAY}</button>
            <button type="button" data-media="next" title="Siguiente"><svg viewBox="0 0 16 16"><path d="M8 3v10l6.5-5zM1.5 3v10L8 8z"/></svg></button>
        </div>
    `;
}

function buildWeatherOrbHTML(w) {
    return `
        <div class="wo-orb"><svg class="wo-cloud" viewBox="0 0 64 40"><path d="M18 38a12 12 0 0 1-1.6-23.9A16 16 0 0 1 47 12.5 11 11 0 1 1 49 38z"/></svg></div>
        <div class="wo-text">
            <div class="wo-city" data-bind="city"></div>
            <div class="wo-desc" data-bind="weather"></div>
        </div>
    `;
}

function buildRecycleBinHTML(w) {
    return `
        <button type="button" class="rb-open" data-open="shell:RecycleBinFolder" title="Abrir la papelera">
            <span class="rb-text">
                <span class="rb-title" data-bind="bin-title"></span>
                <span class="rb-line" data-bind="bin-count"></span>
                <span class="rb-line" data-bind="bin-size"></span>
            </span>
            <svg class="rb-icon" viewBox="0 0 32 36"><path d="M4 9h24l-2 25H6zM2 5h28v3H2zM11 1h10v3H11z" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round"/><path d="M12 15v14M16 15v14M20 15v14" stroke="currentColor" stroke-width="2"/></svg>
        </button>
    `;
}

// Music controls and the recycle bin go to the host.
document.addEventListener('click', e => {
    const media = e.target.closest('[data-media]');
    if (media) {
        e.stopPropagation();
        window.chrome?.webview?.postMessage(JSON.stringify({ action: 'media', op: media.dataset.media }));
        return;
    }
    const open = e.target.closest('[data-open]');
    if (open) {
        e.stopPropagation();
        window.chrome?.webview?.postMessage(JSON.stringify({ action: 'open_shell', target: open.dataset.open }));
    }
}, true);

// ---------- Letter styles: "Letras Liquid Glass" and "Letras Invertidas" ----------
// No panel: the letters themselves carry the effect. Each text element is filled with the wallpaper slice that is
// behind it (background-clip: text). Glass letters shift and brighten that slice like a lens and get a glass rim;
// inverted letters show it with its colours inverted.
function markTextNodes(el) {
    if (!el.matches('.theme-text-glass, .theme-text-invert')) return;
    el.querySelectorAll('.glass-content-wrap *').forEach(n => {
        if (n.closest('svg')) return;
        const hasText = [...n.childNodes].some(c => c.nodeType === 3 && c.textContent.trim());
        n.classList.toggle('lgt', hasText);
    });
}

function updateLetterSlices() {
    const wall = window.LiquidGlass && LiquidGlass.wallpaper();
    document.body.classList.toggle('lgt-ready', !!(wall && wall.url));
    if (!wall || !wall.url) return;
    document.querySelectorAll('.widget.theme-text-glass, .widget.theme-text-invert').forEach(widget => {
        markTextNodes(widget);
        const lens = widget.classList.contains('theme-text-glass');
        widget.querySelectorAll('.lgt').forEach(n => {
            const r = n.getBoundingClientRect();
            if (!r.width || !n.offsetWidth) return;
            const k = r.width / n.offsetWidth;
            // Glass: the slice is magnified a little and shifted down, like light bent through thick glass.
            const mag = lens ? 1.06 : 1;
            const dx = lens ? -r.width * 0.03 / k : 0, dy = lens ? 4 / k : 0;
            n.style.setProperty('--lgt-wall', `url("${wall.url}")`);
            n.style.setProperty('--lgt-size', `${wall.w * mag / k}px ${wall.h * mag / k}px`);
            n.style.setProperty('--lgt-pos', `${(wall.x - r.left) / k + dx}px ${(wall.y - r.top) / k + dy}px`);
        });
    });
}

setInterval(updateLetterSlices, 300);


// ---------- More widgets: popular modern-desktop designs and game-style (pixel) widgets ----------
// All original: the pixel and dot lettering comes from our own 5x7 font below, no third-party fonts or art.

const FONT_5X7 = {
    '0': ['.###.', '#...#', '#..##', '#.#.#', '##..#', '#...#', '.###.'],
    '1': ['..#..', '.##..', '..#..', '..#..', '..#..', '..#..', '.###.'],
    '2': ['.###.', '#...#', '....#', '...#.', '..#..', '.#...', '#####'],
    '3': ['####.', '....#', '....#', '.###.', '....#', '....#', '####.'],
    '4': ['...#.', '..##.', '.#.#.', '#..#.', '#####', '...#.', '...#.'],
    '5': ['#####', '#....', '####.', '....#', '....#', '#...#', '.###.'],
    '6': ['..##.', '.#...', '#....', '####.', '#...#', '#...#', '.###.'],
    '7': ['#####', '....#', '...#.', '..#..', '.#...', '.#...', '.#...'],
    '8': ['.###.', '#...#', '#...#', '.###.', '#...#', '#...#', '.###.'],
    '9': ['.###.', '#...#', '#...#', '.####', '....#', '...#.', '.##..'],
    'A': ['.###.', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'],
    'B': ['####.', '#...#', '#...#', '####.', '#...#', '#...#', '####.'],
    'C': ['.###.', '#...#', '#....', '#....', '#....', '#...#', '.###.'],
    'D': ['####.', '#...#', '#...#', '#...#', '#...#', '#...#', '####.'],
    'E': ['#####', '#....', '#....', '####.', '#....', '#....', '#####'],
    'F': ['#####', '#....', '#....', '####.', '#....', '#....', '#....'],
    'G': ['.###.', '#...#', '#....', '#.###', '#...#', '#...#', '.####'],
    'H': ['#...#', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'],
    'I': ['.###.', '..#..', '..#..', '..#..', '..#..', '..#..', '.###.'],
    'J': ['..###', '...#.', '...#.', '...#.', '...#.', '#..#.', '.##..'],
    'K': ['#...#', '#..#.', '#.#..', '##...', '#.#..', '#..#.', '#...#'],
    'L': ['#....', '#....', '#....', '#....', '#....', '#....', '#####'],
    'M': ['#...#', '##.##', '#.#.#', '#.#.#', '#...#', '#...#', '#...#'],
    'N': ['#...#', '#...#', '##..#', '#.#.#', '#..##', '#...#', '#...#'],
    'O': ['.###.', '#...#', '#...#', '#...#', '#...#', '#...#', '.###.'],
    'P': ['####.', '#...#', '#...#', '####.', '#....', '#....', '#....'],
    'Q': ['.###.', '#...#', '#...#', '#...#', '#.#.#', '#..#.', '.##.#'],
    'R': ['####.', '#...#', '#...#', '####.', '#.#..', '#..#.', '#...#'],
    'S': ['.####', '#....', '#....', '.###.', '....#', '....#', '####.'],
    'T': ['#####', '..#..', '..#..', '..#..', '..#..', '..#..', '..#..'],
    'U': ['#...#', '#...#', '#...#', '#...#', '#...#', '#...#', '.###.'],
    'V': ['#...#', '#...#', '#...#', '#...#', '#...#', '.#.#.', '..#..'],
    'W': ['#...#', '#...#', '#...#', '#.#.#', '#.#.#', '#.#.#', '.#.#.'],
    'X': ['#...#', '#...#', '.#.#.', '..#..', '.#.#.', '#...#', '#...#'],
    'Y': ['#...#', '#...#', '.#.#.', '..#..', '..#..', '..#..', '..#..'],
    'Z': ['#####', '....#', '...#.', '..#..', '.#...', '#....', '#####'],
    ':': ['.', '#', '#', '.', '#', '#', '.'],
    '.': ['.', '.', '.', '.', '.', '.', '#'],
    '-': ['...', '...', '...', '###', '...', '...', '...'],
    '%': ['##..#', '##.#.', '...#.', '..#..', '.#...', '.#.##', '#..##'],
    ' ': ['...', '...', '...', '...', '...', '...', '...']
};
const ACCENTS = { 'Á': 'A', 'É': 'E', 'Í': 'I', 'Ó': 'O', 'Ú': 'U', 'Ü': 'U', 'Ñ': 'N' };

/** Text drawn with the 5x7 font: square blocks with a shadow (pixel) or round dots (dot matrix). */
function pixelText(text, cell, shape) {
    const glyphs = [...String(text).toUpperCase()].map(ch => FONT_5X7[ACCENTS[ch] || ch] || FONT_5X7[' ']);
    const gap = 1;
    let x = 0;
    const parts = [];
    for (const g of glyphs) {
        const w = g[0].length;
        g.forEach((row, y) => [...row].forEach((c, cx) => {
            if (c !== '#') return;
            const px = (x + cx) * cell, py = y * cell;
            if (shape === 'dot') {
                parts.push(`<circle cx="${px + cell / 2}" cy="${py + cell / 2}" r="${cell * 0.38}"/>`);
            } else {
                // A block with a darker bottom-right edge, like an extruded cube.
                parts.push(`<rect class="px-shade" x="${px + cell * 0.18}" y="${py + cell * 0.18}" width="${cell}" height="${cell}"/>`);
                parts.push(`<rect x="${px}" y="${py}" width="${cell}" height="${cell}"/>`);
            }
        }));
        x += w + gap;
    }
    const width = Math.max(1, (x - gap) * cell + cell * 0.2), height = 7 * cell + cell * 0.2;
    return `<svg class="pxt ${shape === 'dot' ? 'dots' : 'blocks'}" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${parts.join('')}</svg>`;
}

function dayOfYear(d) {
    return Math.floor((d - new Date(d.getFullYear(), 0, 0)) / 86400000);
}

function hhmm(w, now) {
    let h = now.getHours();
    if (w.Is24Hour === false) h = h % 12 || 12;
    return `${String(h).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
}

const QUOTES = [
    ['La simplicidad es la máxima sofisticación.', 'Leonardo da Vinci'],
    ['Lo que hacemos en la vida resuena en la eternidad.', 'Marco Aurelio'],
    ['Conócete a ti mismo.', 'Sócrates'],
    ['El que tiene un porqué para vivir puede soportar casi cualquier cómo.', 'Friedrich Nietzsche'],
    ['La felicidad depende de nosotros mismos.', 'Aristóteles'],
    ['No es que tengamos poco tiempo, es que perdemos mucho.', 'Séneca'],
    ['Caminante, no hay camino, se hace camino al andar.', 'Antonio Machado'],
    ['La imaginación es más importante que el conocimiento.', 'Albert Einstein'],
    ['El secreto de salir adelante es comenzar.', 'Mark Twain'],
    ['Sé el cambio que quieres ver en el mundo.', 'Mahatma Gandhi'],
    ['Donde una puerta se cierra, otra se abre.', 'Miguel de Cervantes'],
    ['La paciencia es amarga, pero su fruto es dulce.', 'Jean-Jacques Rousseau']
];

function heartSvg(fill) {
    // 9x8 pixel heart; fill: 1 full, 0.5 half, 0 empty.
    const rows = ['.##...##.', '####.####', '#########', '#########', '.#######.', '..#####..', '...###...', '....#....'];
    let out = '';
    rows.forEach((r, y) => [...r].forEach((c, x) => {
        if (c !== '#') return;
        const on = fill >= 1 || (fill >= 0.5 && x < 5);
        out += `<rect x="${x}" y="${y}" width="1" height="1" class="${on ? 'h-on' : 'h-off'}"/>`;
    }));
    return `<svg class="heart" viewBox="0 0 9 8" shape-rendering="crispEdges">${out}</svg>`;
}

const EXTRA_WIDGETS = [
    {
        key: 'analog', cls: 'widget-analog',
        build: () => {
            let ticks = '';
            for (let i = 0; i < 60; i++) {
                const big = i % 5 === 0;
                ticks += `<line x1="100" y1="${big ? 12 : 14}" x2="100" y2="${big ? 26 : 20}" class="${big ? 'tk-big' : 'tk'}" transform="rotate(${i * 6} 100 100)"/>`;
            }
            return `<svg class="an-face" viewBox="0 0 200 200">
                <circle cx="100" cy="100" r="96" class="an-ring"/>${ticks}
                <line data-hand="h" x1="100" y1="104" x2="100" y2="54" class="an-h"/>
                <line data-hand="m" x1="100" y1="108" x2="100" y2="30" class="an-m"/>
                <line data-hand="s" x1="100" y1="118" x2="100" y2="22" class="an-s"/>
                <circle cx="100" cy="100" r="4.5" class="an-pin"/></svg>
                <div class="an-date" data-bind="date-short"></div>`;
        }
    },
    {
        key: 'monthcal', cls: 'widget-monthcal',
        build: w => `<div class="mc-head"><span data-bind="mc-month"></span><span class="mc-year" data-bind="mc-year"></span></div><div class="mc-grid" data-cal></div>`
    },
    {
        key: 'dotmatrix', cls: 'widget-dotmatrix',
        build: () => `<div data-pixel="hhmm" data-shape="dot" data-cell="11"></div><div class="dm-sub"><span data-pixel="weekday3" data-shape="dot" data-cell="4"></span><span data-pixel="daynum" data-shape="dot" data-cell="4"></span></div>`
    },
    {
        key: 'rings', cls: 'widget-rings', live: true,
        build: w => {
            const ring = (r, k) => `<circle cx="80" cy="80" r="${r}" class="rg-track"/><circle cx="80" cy="80" r="${r}" class="rg-val rg-${k}" data-ring="${k}" stroke-dasharray="0 999" transform="rotate(-90 80 80)"/>`;
            return `<svg class="rg-svg" viewBox="0 0 160 160">${ring(68, 'cpu')}${ring(50, 'ram')}${ring(32, 'bat')}</svg>
                <div class="rg-legend">
                    <div><i class="rg-dot rg-cpu"></i><b>CPU</b><span data-bind="sys-cpu"></span></div>
                    <div><i class="rg-dot rg-ram"></i><b>RAM</b><span data-bind="sys-ram"></span></div>
                    <div><i class="rg-dot rg-bat"></i><b>${isEn(w) ? 'BATTERY' : 'BATERÍA'}</b><span data-bind="sys-bat"></span></div>
                </div>`;
        }
    },
    {
        key: 'quote', cls: 'widget-quote',
        build: () => {
            const q = QUOTES[dayOfYear(new Date()) % QUOTES.length];
            return `<div class="qt-mark">“</div><div class="qt-text">${q[0]}</div><div class="qt-author">— ${q[1]}</div>`;
        }
    },
    {
        key: 'pixelclock', cls: 'widget-pixelclock',
        build: w => `<div data-pixel="hhmm" data-cell="9"></div><div class="pc-sub"><span data-pixel="daycount" data-cell="3.4"></span></div><div class="pc-sky"><i class="pc-sun"></i></div>`
    },
    {
        key: 'hearts', cls: 'widget-hearts', live: true,
        build: w => `<div class="ht-label" data-pixel="batlabel" data-cell="2.6"></div><div class="ht-row" data-hearts></div>
            <div class="ht-xp"><div class="ht-xp-fill"></div><span class="ht-level" data-pixel="level" data-cell="2.6"></span></div>`
    },
    {
        key: 'arcade', cls: 'widget-arcade',
        build: w => `<div class="ar-top"><span data-pixel="oneup" data-cell="3"></span><span data-pixel="hiscore" data-cell="3"></span></div>
            <div class="ar-score" data-pixel="hhmmss" data-cell="7"></div><div class="ar-coin" data-pixel="coin" data-cell="3"></div>`
    }
];

function extraValue(w, kind, now) {
    const lang = isEn(w) ? 'en-US' : 'es-ES';
    const sys = liveData.sys;
    switch (kind) {
        case 'hhmm': return hhmm(w, now);
        case 'hhmmss': return `${hhmm(w, now)}:${String(now.getSeconds()).padStart(2, '0')}`;
        case 'weekday3': return now.toLocaleDateString(lang, { weekday: 'short' }).replace('.', '').slice(0, 3);
        case 'daynum': return String(now.getDate()).padStart(2, '0');
        case 'daycount': return `${isEn(w) ? 'DAY' : 'DIA'} ${dayOfYear(now)}`;
        case 'batlabel': return sys && sys.Battery != null ? `${isEn(w) ? 'LIFE' : 'VIDA'} ${sys.Battery}%` : (isEn(w) ? 'LIFE' : 'VIDA');
        case 'level': return `${isEn(w) ? 'LV' : 'NV'} ${now.getDate()}`;
        case 'oneup': return '1UP';
        case 'hiscore': return 'HI-SCORE';
        case 'coin': return 'INSERT COIN';
    }
    return '';
}

function updateExtraBindings(el, w, now) {
    el.querySelectorAll('[data-pixel]').forEach(n => {
        const v = extraValue(w, n.dataset.pixel, now);
        if (n.dataset.v === v) return;
        n.dataset.v = v;
        n.innerHTML = pixelText(v, Number(n.dataset.cell) || 6, n.dataset.shape);
    });
    // Analog hands (the second hand ticks, the others glide).
    const s = now.getSeconds(), m = now.getMinutes() + s / 60, h = (now.getHours() % 12) + m / 60;
    el.querySelectorAll('[data-hand]').forEach(hand => {
        const deg = hand.dataset.hand === 'h' ? h * 30 : hand.dataset.hand === 'm' ? m * 6 : s * 6;
        hand.setAttribute('transform', `rotate(${deg} 100 100)`);
    });
    // Month calendar: rebuilt when the day changes.
    el.querySelectorAll('[data-cal]').forEach(grid => {
        const key = now.toDateString();
        if (grid.dataset.day === key) return;
        grid.dataset.day = key;
        const lang = isEn(w) ? 'en-US' : 'es-ES';
        const first = new Date(now.getFullYear(), now.getMonth(), 1);
        const days = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
        const start = (first.getDay() + 6) % 7; // weeks start on Monday
        const names = isEn(w) ? ['M', 'T', 'W', 'T', 'F', 'S', 'S'] : ['L', 'M', 'X', 'J', 'V', 'S', 'D'];
        let html = names.map(n => `<span class="mc-wd">${n}</span>`).join('');
        for (let i = 0; i < start; i++) html += '<span></span>';
        for (let d = 1; d <= days; d++) html += `<span class="mc-d${d === now.getDate() ? ' today' : ''}">${d}</span>`;
        grid.innerHTML = html;
    });
    // System rings.
    const sys = liveData.sys;
    el.querySelectorAll('[data-ring]').forEach(c => {
        const v = !sys ? 0 : c.dataset.ring === 'cpu' ? sys.Cpu : c.dataset.ring === 'ram' ? sys.Ram : (sys.Battery ?? 100);
        const len = 2 * Math.PI * Number(c.getAttribute('r'));
        c.setAttribute('stroke-dasharray', `${(Math.max(0, Math.min(100, v)) / 100 * len).toFixed(1)} ${len.toFixed(1)}`);
    });
    // Hearts (battery) and the experience bar (how much of the day has gone by).
    el.querySelectorAll('[data-hearts]').forEach(row => {
        const pct = sys && sys.Battery != null ? sys.Battery : 100;
        const key = String(Math.round(pct / 5));
        if (row.dataset.v === key) return;
        row.dataset.v = key;
        let html = '';
        for (let i = 0; i < 10; i++) html += heartSvg(Math.max(0, Math.min(1, pct / 10 - i)));
        row.innerHTML = html;
    });
    el.querySelectorAll('.ht-xp-fill').forEach(f => {
        f.style.width = `${((now.getHours() * 60 + now.getMinutes()) / 1440 * 100).toFixed(1)}%`;
    });
    // Pixel sun crossing the sky through the day.
    el.querySelectorAll('.pc-sun').forEach(sun => {
        const t = (now.getHours() * 60 + now.getMinutes()) / 1440;
        sun.style.left = `${(t * 100).toFixed(1)}%`;
        sun.classList.toggle('moon', now.getHours() < 6 || now.getHours() >= 19);
    });
    widgetUpdaters.forEach(f => f(el, w, now));
}


// ---------- Widgets: world clock, year progress, pomodoro, 5-day forecast, moon phase, countdown, week ----------
// Each one builds its markup once; the updaters below refresh it every second (updateExtraBindings calls them).
const widgetUpdaters = [];
const widgetActions = {};
const wLang = w => (isEn(w) ? 'en-US' : 'es-ES');

// World clock: here plus three big cities, with how far ahead or behind they are.
const WORLD_CITIES = [['local', 'Aquí', 'Here'], ['America/New_York', 'Nueva York', 'New York'], ['Europe/Madrid', 'Madrid', 'Madrid'], ['Asia/Tokyo', 'Tokio', 'Tokyo']];
function zoneParts(now, tz) {
    const o = tz === 'local' ? {} : { timeZone: tz };
    const p = Object.fromEntries(new Intl.DateTimeFormat('en-US', { ...o, year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', hourCycle: 'h23' })
        .formatToParts(now).map(x => [x.type, x.value]));
    return { day: Date.UTC(+p.year, +p.month - 1, +p.day), mins: (+p.hour) * 60 + (+p.minute), h: +p.hour, m: +p.minute };
}
EXTRA_WIDGETS.push({
    key: 'worldclock', cls: 'widget-worldclock',
    build: w => WORLD_CITIES.map(([tz, es, en]) => `<div class="wc-row" data-tz="${tz}"><div><div class="wc-city">${isEn(w) ? en : es}</div><div class="wc-off"></div></div><div class="wc-time"></div></div>`).join('')
});
widgetUpdaters.push((el, w, now) => {
    const here = zoneParts(now, 'local');
    el.querySelectorAll('.wc-row').forEach(row => {
        const z = zoneParts(now, row.dataset.tz);
        let h = z.h;
        const ampm = w.Is24Hour === false ? (h >= 12 ? ' PM' : ' AM') : '';
        if (ampm) h = h % 12 || 12;
        row.querySelector('.wc-time').textContent = `${String(h).padStart(2, '0')}:${String(z.m).padStart(2, '0')}${ampm}`;
        if (row.dataset.tz === 'local') { row.querySelector('.wc-off').textContent = isEn(w) ? 'Local time' : 'Hora local'; return; }
        const diffMin = (z.day - here.day) / 60000 + z.mins - here.mins, dd = Math.round((z.day - here.day) / 86400000);
        const hrs = Math.round(diffMin / 30) / 2;
        const day = dd > 0 ? (isEn(w) ? 'Tomorrow' : 'Mañana') : dd < 0 ? (isEn(w) ? 'Yesterday' : 'Ayer') : (isEn(w) ? 'Today' : 'Hoy');
        row.querySelector('.wc-off').textContent = `${day}, ${hrs >= 0 ? '+' : ''}${hrs} h`;
    });
});

// Progress of the day, week, month and year.
EXTRA_WIDGETS.push({
    key: 'yearprogress', cls: 'widget-yearprogress',
    build: w => (isEn(w) ? ['Day', 'Week', 'Month', 'Year'] : ['Día', 'Semana', 'Mes', 'Año'])
        .map((n, i) => `<div class="yp-row"><div class="yp-head"><span>${n}</span><b data-yp="${i}"></b></div><div class="yp-bar"><i data-ypb="${i}"></i></div></div>`).join('')
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-yearprogress')) return;
    const dayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate());
    const weekStart = new Date(dayStart); weekStart.setDate(dayStart.getDate() - (dayStart.getDay() + 6) % 7);
    const span = (a, b) => Math.max(0, Math.min(1, (now - a) / (b - a)));
    const v = [
        span(dayStart, new Date(dayStart.getTime() + 86400000)),
        span(weekStart, new Date(weekStart.getTime() + 7 * 86400000)),
        span(new Date(now.getFullYear(), now.getMonth(), 1), new Date(now.getFullYear(), now.getMonth() + 1, 1)),
        span(new Date(now.getFullYear(), 0, 1), new Date(now.getFullYear() + 1, 0, 1))
    ];
    v.forEach((x, i) => {
        const t = el.querySelector(`[data-yp="${i}"]`), b = el.querySelector(`[data-ypb="${i}"]`);
        if (t) t.textContent = `${Math.floor(x * 100)}%`;
        if (b) b.style.width = `${(x * 100).toFixed(2)}%`;
    });
});

// Pomodoro: 25 minutes of focus, 5 of rest. Click the play button to start / pause, the arrow to reset.
const POMO = { focus: 25 * 60, rest: 5 * 60 };
const pomoState = {};
function pomo(w) { return (pomoState[w.Id] ??= { mode: 'focus', left: POMO.focus, running: false, endAt: 0 }); }
EXTRA_WIDGETS.push({
    key: 'pomodoro', cls: 'widget-pomodoro',
    build: w => `<div class="pm-dial"><svg viewBox="0 0 120 120"><circle cx="60" cy="60" r="52" class="pm-track"/><circle cx="60" cy="60" r="52" class="pm-val" transform="rotate(-90 60 60)"/></svg>
        <div class="pm-center"><div class="pm-time"></div><div class="pm-mode"></div></div></div>
        <div class="pm-btns"><button class="pm-btn" data-action="pomo-toggle"></button><button class="pm-btn" data-action="pomo-reset" title="${isEn(w) ? 'Reset' : 'Reiniciar'}">↺</button></div>`
});
widgetActions['pomo-toggle'] = el => {
    const s = pomo(el.widgetData);
    if (s.running) { s.left = Math.max(0, (s.endAt - Date.now()) / 1000); s.running = false; }
    else { s.endAt = Date.now() + s.left * 1000; s.running = true; }
    updateBindings(el);
};
widgetActions['pomo-reset'] = el => {
    pomoState[el.widgetData.Id] = { mode: 'focus', left: POMO.focus, running: false, endAt: 0 };
    updateBindings(el);
};
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-pomodoro')) return;
    const s = pomo(w);
    if (s.running) {
        s.left = Math.max(0, (s.endAt - Date.now()) / 1000);
        if (s.left <= 0) {
            // Switch between focus and rest; the dial flashes to say so.
            s.mode = s.mode === 'focus' ? 'rest' : 'focus';
            s.left = POMO[s.mode];
            s.endAt = Date.now() + s.left * 1000;
            el.classList.remove('pm-flash'); void el.offsetWidth; el.classList.add('pm-flash');
        }
    }
    const secs = Math.ceil(s.left), len = 2 * Math.PI * 52;
    el.querySelector('.pm-time').textContent = `${String(Math.floor(secs / 60)).padStart(2, '0')}:${String(secs % 60).padStart(2, '0')}`;
    el.querySelector('.pm-mode').textContent = s.mode === 'focus' ? (isEn(w) ? 'FOCUS' : 'ENFOQUE') : (isEn(w) ? 'BREAK' : 'DESCANSO');
    el.querySelector('.pm-val').setAttribute('stroke-dasharray', `${(s.left / POMO[s.mode] * len).toFixed(1)} ${len.toFixed(1)}`);
    el.querySelector('[data-action="pomo-toggle"]').textContent = s.running ? '❚❚' : '▶';
    el.classList.toggle('pm-rest', s.mode === 'rest');
});

// 5-day forecast (Open-Meteo daily data, fetched together with the current weather).
EXTRA_WIDGETS.push({
    key: 'forecast', cls: 'widget-forecast',
    build: w => `<div class="fc-head"><span class="fc-city"></span><span class="fc-now"></span></div><div class="fc-days"></div>`
});
function renderForecast(el) {
    const w = el.widgetData || {};
    const wx = getWeather(w);
    const city = w.CityName && w.CityName !== 'Local' ? w.CityName : (isEn(w) ? 'Your area' : 'Tu zona');
    el.querySelector('.fc-city').textContent = city;
    el.querySelector('.fc-now').textContent = wx.temp || '--°';
    const days = el.querySelector('.fc-days');
    const key = JSON.stringify(wx.days || []);
    if (days.dataset.v === key) return;
    days.dataset.v = key;
    if (!wx.days || !wx.days.length) {
        days.innerHTML = `<div class="fc-empty">${wx.failed ? (isEn(w) ? 'No weather data' : 'Sin datos del clima') : (isEn(w) ? 'Loading…' : 'Cargando…')}</div>`;
        return;
    }
    days.innerHTML = wx.days.slice(0, 5).map((d, i) => {
        const info = WEATHER_CODES.find(c => d.code <= c[0]) || WEATHER_CODES[WEATHER_CODES.length - 1];
        const name = i === 0 ? (isEn(w) ? 'Today' : 'Hoy') : new Date(d.date + 'T12:00').toLocaleDateString(wLang(w), { weekday: 'short' }).replace('.', '');
        return `<div class="fc-day"><span class="fc-name">${name}</span><span class="fc-ico">${SVGS[info[3]] || SVGS.sun}</span><span class="fc-max">${d.max}°</span><span class="fc-min">${d.min}°</span></div>`;
    }).join('');
}
widgetUpdaters.push(el => { if (el.classList.contains('widget-forecast')) renderForecast(el); });

// Moon phase: the lit part drawn from the phase, with its name and how much is lit.
const SYNODIC = 29.530588853, NEW_MOON_EPOCH = Date.UTC(2000, 0, 6, 18, 14);
EXTRA_WIDGETS.push({
    key: 'moonphase', cls: 'widget-moonphase',
    build: () => `<svg class="mn-svg" viewBox="0 0 100 100"><defs><radialGradient id="mnLit" cx="42%" cy="40%" r="65%"><stop offset="0" stop-color="#fbf8ef"/><stop offset="1" stop-color="#cfc9b8"/></radialGradient>
        <clipPath id="mnClip"><path class="mn-lit-path"/></clipPath></defs>
        <circle cx="50" cy="50" r="40" class="mn-dark"/>
        <g clip-path="url(#mnClip)"><circle cx="50" cy="50" r="40" fill="url(#mnLit)"/>
        <circle cx="38" cy="36" r="7" class="mn-crater"/><circle cx="60" cy="58" r="9" class="mn-crater"/><circle cx="57" cy="30" r="4" class="mn-crater"/><circle cx="34" cy="62" r="5" class="mn-crater"/><circle cx="70" cy="42" r="3.5" class="mn-crater"/></g></svg>
        <div class="mn-text"><div class="mn-name"></div><div class="mn-ill"></div><div class="mn-next"></div></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-moonphase')) return;
    const age = (((now.getTime() - NEW_MOON_EPOCH) / 86400000) % SYNODIC + SYNODIC) % SYNODIC, p = age / SYNODIC;
    const k = Math.cos(2 * Math.PI * p), rx = Math.abs(k) * 40, waxing = p < 0.5, crescent = k > 0;
    // Outer edge along the lit side, then back along the terminator (an ellipse).
    const d = `M50,10 A40,40 0 0,${waxing ? 1 : 0} 50,90 A${rx.toFixed(2)},40 0 0,${waxing === crescent ? 0 : 1} 50,10 Z`;
    el.querySelector('.mn-lit-path').setAttribute('d', d);
    const names = isEn(w)
        ? ['New moon', 'Waxing crescent', 'First quarter', 'Waxing gibbous', 'Full moon', 'Waning gibbous', 'Last quarter', 'Waning crescent']
        : ['Luna nueva', 'Luna creciente', 'Cuarto creciente', 'Gibosa creciente', 'Luna llena', 'Gibosa menguante', 'Cuarto menguante', 'Luna menguante'];
    const idx = p < 0.03 || p > 0.97 ? 0 : p < 0.22 ? 1 : p < 0.28 ? 2 : p < 0.47 ? 3 : p < 0.53 ? 4 : p < 0.72 ? 5 : p < 0.78 ? 6 : 7;
    const toFull = Math.round(((0.5 - p + 1) % 1) * SYNODIC);
    el.querySelector('.mn-name').textContent = names[idx];
    el.querySelector('.mn-ill').textContent = `${isEn(w) ? 'Lit' : 'Iluminada'} ${Math.round((1 - k) / 2 * 100)}%`;
    el.querySelector('.mn-next').textContent = idx === 4 ? '' : isEn(w) ? `Full moon in ${toFull} d` : `Luna llena en ${toFull} días`;
});

// Countdown to the next big date of the year (Christmas or New Year).
EXTRA_WIDGETS.push({
    key: 'countdown', cls: 'widget-countdown',
    build: () => `<div class="cd-num"></div><div class="cd-what"></div><div class="cd-rest"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-countdown')) return;
    const y = now.getFullYear();
    const events = [[new Date(y, 11, 25), isEn(w) ? 'Christmas' : 'Navidad', isEn(w) ? 'Merry Christmas!' : '¡Feliz Navidad!'],
        [new Date(y + 1, 0, 1), isEn(w) ? 'New Year' : 'Año Nuevo', isEn(w) ? 'Happy New Year!' : '¡Feliz Año Nuevo!']];
    if (now.getMonth() === 0 && now.getDate() === 1) events.unshift([new Date(y, 0, 1), '', isEn(w) ? 'Happy New Year!' : '¡Feliz Año Nuevo!']);
    const [date, name, greet] = events.find(([d]) => now < new Date(d.getTime() + 86400000));
    const ms = date - now;
    if (ms <= 0) {
        el.querySelector('.cd-num').textContent = '🎉';
        el.querySelector('.cd-what').textContent = greet;
        el.querySelector('.cd-rest').textContent = '';
        return;
    }
    const days = Math.floor(ms / 86400000), hrs = Math.floor(ms / 3600000) % 24, mins = Math.floor(ms / 60000) % 60;
    el.querySelector('.cd-num').textContent = days;
    el.querySelector('.cd-what').textContent = isEn(w) ? `${days === 1 ? 'day' : 'days'} to ${name}` : `${days === 1 ? 'día' : 'días'} para ${name}`;
    el.querySelector('.cd-rest').textContent = isEn(w) ? `and ${hrs} h ${mins} min` : `y ${hrs} h ${mins} min`;
});

// This week: Monday to Sunday with the date, today in the accent colour.
EXTRA_WIDGETS.push({
    key: 'weekstrip', cls: 'widget-weekstrip',
    build: () => `<div class="wk-month"></div><div class="wk-days"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-weekstrip')) return;
    const box = el.querySelector('.wk-days'), key = now.toDateString();
    if (box.dataset.day === key) return;
    box.dataset.day = key;
    const month = now.toLocaleDateString(wLang(w), { month: 'long', year: 'numeric' }).replace(' de ', ' ');
    el.querySelector('.wk-month').textContent = month.charAt(0).toUpperCase() + month.slice(1);
    const names = isEn(w) ? ['M', 'T', 'W', 'T', 'F', 'S', 'S'] : ['L', 'M', 'X', 'J', 'V', 'S', 'D'];
    const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - (now.getDay() + 6) % 7);
    box.innerHTML = names.map((n, i) => {
        const d = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
        return `<div class="wk-day${d.toDateString() === key ? ' today' : ''}"><span>${n}</span><b>${d.getDate()}</b></div>`;
    }).join('');
});


// ---------- Rice widgets (Hyprland / eww style): profile, neofetch, gauges, player, lock-screen clock, power ----------
const riceGreeting = (w, h) => isEn(w) ? (h < 12 ? 'Good morning' : h < 19 ? 'Good afternoon' : 'Good evening') : (h < 12 ? 'Buenos días' : h < 19 ? 'Buenas tardes' : 'Buenas noches');
function riceUptime(w, secs) {
    if (secs == null) return '—';
    const d = Math.floor(secs / 86400), h = Math.floor(secs / 3600) % 24, m = Math.floor(secs / 60) % 60;
    return (d ? `${d} d ` : '') + (d || h ? `${h} h ` : '') + `${m} min`;
}
const ICON = {
    cpu: '<svg viewBox="0 0 24 24"><path d="M9 2v2H7a3 3 0 0 0-3 3v2H2v2h2v2H2v2h2v2a3 3 0 0 0 3 3h2v2h2v-2h2v2h2v-2h2a3 3 0 0 0 3-3v-2h2v-2h-2v-2h2V9h-2V7a3 3 0 0 0-3-3h-2V2h-2v2h-2V2zm-1 6h8v8H8z"/></svg>',
    ram: '<svg viewBox="0 0 24 24"><path d="M2 7h20v8h-2v2h-2v-2h-2v2h-2v-2h-2v2H8v-2H6v2H4v-2H2zm4 2v3h2V9zm4 0v3h2V9zm4 0v3h2V9z"/></svg>',
    disk: '<svg viewBox="0 0 24 24"><path d="M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zm13 11a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3zM5 7v4h14V7z"/></svg>',
    bat: '<svg viewBox="0 0 24 24"><path d="M3 7h15a2 2 0 0 1 2 2v1h2v4h-2v1a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2zm1 3v4h11v-4z"/></svg>',
    lock: '<svg viewBox="0 0 24 24"><path d="M12 2a5 5 0 0 1 5 5v3h1a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h1V7a5 5 0 0 1 5-5zm0 2a3 3 0 0 0-3 3v3h6V7a3 3 0 0 0-3-3z"/></svg>',
    sleep: '<svg viewBox="0 0 24 24"><path d="M12.5 2A9 9 0 1 0 22 12.4 7 7 0 0 1 12.5 2z"/></svg>',
    restart: '<svg viewBox="0 0 24 24"><path d="M12 4a8 8 0 1 1-7.4 5H7l-3.5-4L0 9h2.5A10 10 0 1 0 12 2z"/></svg>',
    shutdown: '<svg viewBox="0 0 24 24"><path d="M11 2h2v10h-2zm-4.2 3.3 1.4 1.4a6 6 0 1 0 7.6 0l1.4-1.4A8 8 0 1 1 6.8 5.3z"/></svg>'
};

// Profile: account picture, greeting, name and uptime.
EXTRA_WIDGETS.push({
    key: 'riceprofile', cls: 'widget-riceprofile', live: true,
    build: () => `<div class="rp-avatar"><span></span></div><div class="rp-text"><div class="rp-hi"></div><div class="rp-name"></div><div class="rp-up"></div></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-riceprofile')) return;
    const u = liveData.user || {}, sys = liveData.sys || {};
    const av = el.querySelector('.rp-avatar');
    const url = u.Avatar ? `url("${u.Avatar}")` : '';
    if (av.style.backgroundImage !== url) av.style.backgroundImage = url;
    av.querySelector('span').textContent = u.Avatar ? '' : (u.Name || '?').trim().charAt(0).toUpperCase();
    el.querySelector('.rp-hi').textContent = `${riceGreeting(w, now.getHours())},`;
    el.querySelector('.rp-name').textContent = u.Name || '';
    el.querySelector('.rp-up').textContent = `${isEn(w) ? 'up' : 'encendido'} ${riceUptime(w, sys.Uptime)}`;
});

// Neofetch: the PC described like the terminal tool, with the palette swatches underneath.
EXTRA_WIDGETS.push({
    key: 'neofetch', cls: 'widget-neofetch', live: true,
    build: () => `<div class="nf-logo"><i></i><i></i><i></i><i></i></div><div class="nf-lines"></div>`
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-neofetch')) return;
    const u = liveData.user || {}, i = liveData.info || {}, s = liveData.sys || {};
    const rows = [
        ['OS', i.Os], [isEn(w) ? 'Host' : 'Equipo', i.Host], ['Build', i.Kernel], ['Uptime', riceUptime(w, s.Uptime)],
        ['CPU', (i.Cpu || '').replace(/\(R\)|\(TM\)|CPU|Processor|\d+-Core/gi, '').replace(/\s+/g, ' ').trim()],
        ['GPU', i.Gpu], [isEn(w) ? 'Memory' : 'Memoria', s.RamTotalGb ? `${s.RamUsedGb} / ${s.RamTotalGb} GiB` : null],
        [isEn(w) ? 'Disk' : 'Disco', s.Disk != null ? `${s.Disk}%` : null], [isEn(w) ? 'Resolution' : 'Pantalla', i.Resolution]
    ].filter(r => r[1]);
    const login = (u.Login || 'user').toLowerCase(), host = (i.Host || 'pc').toLowerCase();
    const html = `<div class="nf-title"><b>${login}</b>@<b>${host}</b></div><div class="nf-rule">${'─'.repeat(login.length + host.length + 1)}</div>`
        + rows.map(([k, v]) => `<div><span class="nf-k">${k}</span> ${String(v).replace(/</g, '&lt;')}</div>`).join('')
        + `<div class="nf-swatches">${['red', 'peach', 'yellow', 'green', 'teal', 'blue', 'mauve', 'pink'].map(c => `<i style="background:var(--${c}, ${({ red: '#f38ba8', peach: '#fab387', yellow: '#f9e2af', green: '#a6e3a1', teal: '#94e2d5', blue: '#89b4fa', mauve: '#cba6f7', pink: '#f5c2e7' })[c]})"></i>`).join('')}</div>`;
    const box = el.querySelector('.nf-lines');
    if (box.dataset.v !== html) { box.dataset.v = html; box.innerHTML = html; }
});

// Gauges: CPU, RAM, disk and battery as rings, each in its palette colour.
const GAUGES = [['cpu', 'CPU', 'peach'], ['ram', 'RAM', 'green'], ['disk', 'DISK', 'blue'], ['bat', 'BAT', 'mauve']];
EXTRA_WIDGETS.push({
    key: 'ricegauges', cls: 'widget-ricegauges', live: true,
    build: w => GAUGES.map(([k, label, c]) => `<div class="rg2" data-g="${k}" style="--c: var(--${c}, ${({ peach: '#fab387', green: '#a6e3a1', blue: '#89b4fa', mauve: '#cba6f7' })[c]})">
        <svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="26" class="rg2-track"/><circle cx="32" cy="32" r="26" class="rg2-val" transform="rotate(-90 32 32)"/></svg>
        <div class="rg2-ico">${ICON[k]}</div><b class="rg2-pct"></b><span class="rg2-lbl">${k === 'disk' && !isEn(w) ? 'DISCO' : label}</span></div>`).join('')
});
widgetUpdaters.push(el => {
    if (!el.classList.contains('widget-ricegauges')) return;
    const s = liveData.sys || {}, len = 2 * Math.PI * 26;
    el.querySelectorAll('.rg2').forEach(g => {
        const k = g.dataset.g, v = k === 'cpu' ? s.Cpu : k === 'ram' ? s.Ram : k === 'disk' ? s.Disk : s.Battery;
        const pct = v == null ? null : Math.max(0, Math.min(100, v));
        g.querySelector('.rg2-val').setAttribute('stroke-dasharray', `${((pct ?? 0) / 100 * len).toFixed(1)} ${len.toFixed(1)}`);
        g.querySelector('.rg2-pct').textContent = pct == null ? (k === 'bat' ? 'AC' : '—') : `${pct}%`;
    });
});

// Player: cover, title, artist, progress and controls over a blurred copy of the cover.
EXTRA_WIDGETS.push({
    key: 'riceplayer', cls: 'widget-riceplayer', live: true,
    build: () => `<div class="rpl-bg"></div><div class="rpl-cover"></div><div class="rpl-main"><div class="rpl-title"></div><div class="rpl-artist"></div>
        <div class="rpl-bar"><i></i></div><div class="rpl-times"><span class="rpl-pos"></span><span class="rpl-dur"></span></div>
        <div class="rpl-ctl"><button data-media="prev">⏮</button><button class="rpl-play" data-media="playpause">▶</button><button data-media="next">⏭</button></div></div>`
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-riceplayer')) return;
    const m = liveData.media;
    const fmt = s => `${Math.floor((s || 0) / 60)}:${String(Math.floor((s || 0) % 60)).padStart(2, '0')}`;
    el.querySelector('.rpl-title').textContent = m && m.Title ? m.Title : (isEn(w) ? 'Nothing playing' : 'Sin reproducción');
    el.querySelector('.rpl-artist').textContent = m && m.Artist ? m.Artist : (isEn(w) ? 'Play music in any app' : 'Pon música en cualquier app');
    el.querySelector('.rpl-bar i').style.width = `${m && m.Duration ? Math.min(100, m.Position / m.Duration * 100) : 0}%`;
    el.querySelector('.rpl-pos').textContent = m && m.Duration ? fmt(m.Position) : '';
    el.querySelector('.rpl-dur').textContent = m && m.Duration ? fmt(m.Duration) : '';
    el.querySelector('.rpl-play').textContent = m && m.Playing ? '⏸' : '▶';
    const art = m && m.Art ? `url("${m.Art}")` : '';
    for (const sel of ['.rpl-cover', '.rpl-bg']) {
        const n = el.querySelector(sel);
        if (n.style.backgroundImage !== art) n.style.backgroundImage = art;
    }
    el.classList.toggle('no-art', !art);
});

// Lock-screen clock (hyprlock style): very big time, the date and a greeting.
EXTRA_WIDGETS.push({
    key: 'hyprlock', cls: 'widget-hyprlock',
    build: () => `<div class="hl-time"></div><div class="hl-date"></div><div class="hl-hi"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-hyprlock')) return;
    el.querySelector('.hl-time').textContent = hhmm(w, now);
    const d = now.toLocaleDateString(wLang(w), { weekday: 'long', day: 'numeric', month: 'long' });
    el.querySelector('.hl-date').textContent = d.charAt(0).toUpperCase() + d.slice(1);
    el.querySelector('.hl-hi').textContent = `${riceGreeting(w, now.getHours())}, ${((liveData.user || {}).Name || '').split(' ')[0]}`.replace(/, $/, '');
});
EXTRA_WIDGETS.find(x => x.key === 'hyprlock').live = true;

// Power menu: lock right away; sleep, restart and shut down ask for a second click within 3 seconds.
const POWER = [['lock', 'Bloquear', 'Lock', 'blue'], ['sleep', 'Suspender', 'Sleep', 'mauve'], ['restart', 'Reiniciar', 'Restart', 'peach'], ['shutdown', 'Apagar', 'Shut down', 'red']];
EXTRA_WIDGETS.push({
    key: 'ricepower', cls: 'widget-ricepower',
    build: w => POWER.map(([k, es, en, c]) => `<button class="pw-btn" data-action="power-${k}" title="${isEn(w) ? en : es}" style="--c: var(--${c}, ${({ blue: '#89b4fa', mauve: '#cba6f7', peach: '#fab387', red: '#f38ba8' })[c]})">${ICON[k]}<span>${isEn(w) ? en : es}</span></button>`).join('')
});
for (const [k, es, en] of POWER) {
    widgetActions[`power-${k}`] = el => {
        const b = el.querySelector(`[data-action="power-${k}"]`);
        if (k !== 'lock' && !b.classList.contains('armed')) {
            el.querySelectorAll('.pw-btn.armed').forEach(x => x.classList.remove('armed'));
            b.classList.add('armed');
            const label = b.querySelector('span'), sure = isEn(el.widgetData) ? 'Sure?' : '¿Seguro?';
            if (label) label.textContent = sure; else b.title = sure;
            clearTimeout(b.disarm);
            b.disarm = setTimeout(() => {
                b.classList.remove('armed');
                if (label) label.textContent = isEn(el.widgetData) ? en : es; else b.title = isEn(el.widgetData) ? en : es;
            }, 3000);
            return;
        }
        window.chrome?.webview?.postMessage(JSON.stringify({ action: 'power', kind: k }));
    };
}


// ---------- Aesthetic desktop widgets (Rainmeter-style setups): stylised month, light music card, audio bars from
// the top edge, minimal now-playing line, minimal power icons. Original drawings; no third-party fonts or art. ----------

// Latin letters drawn with look-alike CJK characters (the "Japanese-style" lettering of aesthetic setups).
const JP_STYLE = { A: 'ハ', B: '乃', C: '匚', D: 'ᗪ', E: 'モ', F: 'キ', G: 'ム', H: '廾', I: '工', J: 'ﾌ', K: 'ズ', L: 'レ', M: '爪',
    N: 'れ', O: 'ロ', P: 'ア', Q: 'Q', R: '尺', S: '与', T: '千', U: 'U', V: 'ﾚ', W: '山', X: 'メ', Y: 'ㄚ', Z: '乙', Ñ: 'れ', Á: 'ハ', É: 'モ', Í: '工', Ó: 'ロ', Ú: 'U' };
const jpStyle = text => [...String(text).toUpperCase()].map(c => JP_STYLE[c] || c).join('');

// Stylised month, the day, the time in words and how much of the day has gone.
EXTRA_WIDGETS.push({
    key: 'aesthmonth', cls: 'widget-aesthmonth',
    build: () => `<div class="am-month"></div><div class="am-day"></div><div class="am-line"></div><div class="am-line am-pct"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-aesthmonth')) return;
    const lang = wLang(w), h = now.getHours();
    const month = now.toLocaleDateString(lang, { month: 'long' });
    el.querySelector('.am-month').textContent = jpStyle(month);
    const wd = now.toLocaleDateString(lang, { weekday: 'long' });
    el.querySelector('.am-day').textContent = `${wd.charAt(0).toUpperCase() + wd.slice(1)} ${String(now.getDate()).padStart(2, '0')}`;
    const part = isEn(w) ? (h < 12 ? 'in the morning' : h < 19 ? 'in the afternoon' : 'at night') : (h < 12 ? 'por la mañana' : h < 19 ? 'por la tarde' : 'por la noche');
    el.querySelector('.am-line').textContent = isEn(w) ? `Currently, the time is ${hhmm(w, now)} ${part}` : `Ahora mismo son las ${hhmm(w, now)} ${part}`;
    const pct = Math.floor((h * 60 + now.getMinutes()) / 1440 * 100);
    el.querySelector('.am-pct').textContent = isEn(w) ? `${pct} % of the day has passed` : `Ha pasado el ${pct} % del día`;
});

// Light music card: cover, note, title, artist and controls.
EXTRA_WIDGETS.push({
    key: 'musiccard', cls: 'widget-musiccard', live: true,
    build: () => `<div class="mc2-art"></div><div class="mc2-body"><span class="mc2-note">♫</span><b class="mc2-title"></b><span class="mc2-artist"></span>
        <div class="mc2-ctl"><button type="button" data-media="prev" title="Anterior"><svg viewBox="0 0 16 16"><path d="M3 3h2v10H3zm2.5 5L13 3v10z"/></svg></button>
        <button type="button" data-media="playpause" class="mc2-play" title="Reproducir / pausa"></button>
        <button type="button" data-media="next" title="Siguiente"><svg viewBox="0 0 16 16"><path d="M11 3h2v10h-2zM3 3l7.5 5L3 13z"/></svg></button></div></div>`
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-musiccard')) return;
    const m = liveData.media;
    el.querySelector('.mc2-title').textContent = m && m.Title ? m.Title : (isEn(w) ? 'Nothing playing' : 'Sin reproducción');
    el.querySelector('.mc2-artist').textContent = m && m.Artist ? m.Artist : '';
    const art = m && m.Art ? `url("${m.Art}")` : '';
    const a = el.querySelector('.mc2-art');
    if (a.style.backgroundImage !== art) a.style.backgroundImage = art;
    const play = el.querySelector('.mc2-play'), playing = !!(m && m.Playing);
    if (play.dataset.p !== String(playing)) {
        play.dataset.p = String(playing);
        play.innerHTML = playing ? '<svg viewBox="0 0 16 16"><path d="M4 3h3v10H4zm5 0h3v10H9z"/></svg>' : '<svg viewBox="0 0 16 16"><path d="M4 2.5v11l9-5.5z"/></svg>';
    }
});

// Audio bars hanging from the top edge, moving with whatever plays (the host streams the system audio spectrum
// only while one of these is on the desktop).
EXTRA_WIDGETS.push({
    key: 'topviz', cls: 'widget-topviz',
    // Any length: the canvas is redrawn at its own size, so a short or vertical bar keeps its look.
    build: w => { const len = Math.max(160, Math.min(1600, Number(w.VizLength) || 1200)); return `<canvas class="tv-canvas" width="${len}" height="150" style="width:${len}px"></canvas>`; }
});
let vizData = null, vizOn = false, vizPeak = 1e-3, vizBars = [];
function vizLoop() {
    const canvases = document.querySelectorAll('.widget-topviz .tv-canvas');
    if (!canvases.length) {
        if (vizOn) { vizOn = false; window.chrome?.webview?.postMessage(JSON.stringify({ action: 'audio', on: false })); }
        return;
    }
    requestAnimationFrame(vizLoop);
    const n = 72;
    if (vizBars.length !== n) vizBars = new Array(n).fill(0);
    let mx = 0;
    if (vizData) for (let i = 1; i < 96; i++) mx = Math.max(mx, vizData[i] || 0);
    vizPeak = Math.max(mx, vizPeak * 0.992, 1e-3);
    for (let i = 0; i < n; i++) {
        // Low notes in the middle, spreading out to both sides.
        const k = 1 + Math.floor(Math.pow(Math.abs(i - n / 2) / (n / 2), 1.4) * 90);
        const v = vizData ? Math.min(1, (vizData[k] || 0) / vizPeak) : 0;
        vizBars[i] += (v - vizBars[i]) * (v > vizBars[i] ? 0.5 : 0.12);
    }
    canvases.forEach(c => {
        const g = c.getContext('2d'), W = c.width, H = c.height;
        g.clearRect(0, 0, W, H);
        g.fillStyle = getComputedStyle(c).color;
        const step = W / n, bw = step * 0.55;
        for (let i = 0; i < n; i++) {
            const h = Math.max(3, vizBars[i] * H);
            g.fillRect(i * step + (step - bw) / 2, 0, bw, h);
        }
    });
}
widgetUpdaters.push(el => {
    if (!el.classList.contains('widget-topviz') || vizOn) return;
    vizOn = true;
    window.chrome?.webview?.postMessage(JSON.stringify({ action: 'audio', on: true }));
    requestAnimationFrame(vizLoop);
});

// Minimal now playing: a record, the artist in the stylised lettering and the title.
EXTRA_WIDGETS.push({
    key: 'musicmini', cls: 'widget-musicmini', live: true,
    build: () => `<svg class="mm-disc" viewBox="0 0 40 40"><circle cx="20" cy="20" r="19"/><circle cx="20" cy="20" r="13" class="mm-groove"/><circle cx="20" cy="20" r="8.5" class="mm-groove"/><circle cx="20" cy="20" r="3.2" class="mm-hole"/></svg>
        <div class="mm-text"><b class="mm-artist"></b><span class="mm-title"></span></div>`
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-musicmini')) return;
    const m = liveData.media;
    el.querySelector('.mm-artist').textContent = jpStyle(m && m.Artist ? m.Artist : (isEn(w) ? 'Music' : 'Música'));
    el.querySelector('.mm-title').textContent = m && m.Title ? m.Title : (isEn(w) ? 'Nothing playing' : 'Sin reproducción');
    el.classList.toggle('playing', !!(m && m.Playing));
});

// Minimal power icons, one above the other (sleep, shut down, restart).
EXTRA_WIDGETS.push({
    key: 'powermini', cls: 'widget-powermini',
    build: w => [['sleep', 'Suspender', 'Sleep'], ['shutdown', 'Apagar', 'Shut down'], ['restart', 'Reiniciar', 'Restart']]
        .map(([k, es, en]) => `<button class="pm2" data-action="power-${k}" title="${isEn(w) ? en : es}">${ICON[k]}</button>`).join('')
});


// ---------- Typographic widgets: horizontal, vertical, our own geometric lettering, Windows fonts ----------

// Our own geometric display lettering (monoline, drawn as SVG strokes on a 100-unit cap height): A without a bar,
// M as two peaks, round O... the futuristic day-name look of aesthetic setups, without anyone else's font.
const GEO = {
    A: [84, 'M0,100 L42,0 L84,100'],
    B: [65, 'M0,0 V100 H40 A25,25 0 0 0 40,50 A25,25 0 0 0 40,0 Z M0,50 H40'],
    C: [86, 'M85.36,14.64 A50,50 0 1 0 85.36,85.36'],
    D: [86, 'M0,0 V100 H36 A50,50 0 0 0 36,0 Z'],
    E: [70, 'M0,0 H70 M0,50 H58 M0,100 H70'],
    F: [64, 'M0,100 V0 H64 M0,50 H52'],
    G: [100, 'M85.36,14.64 A50,50 0 1 0 100,50 H58'],
    H: [80, 'M0,0 V100 M80,0 V100 M0,50 H80'],
    I: [0, 'M0,0 V100'],
    J: [60, 'M60,0 V68 A30,30 0 0 1 0,68'],
    K: [68, 'M0,0 V100 M66,0 L0,56 M24,36 L68,100'],
    L: [58, 'M0,0 V100 H58'],
    M: [124, 'M0,100 L31,0 L62,100 L93,0 L124,100'],
    N: [80, 'M0,100 V0 L80,100 V0'],
    O: [100, 'M50,0 A50,50 0 1 0 50,100 A50,50 0 1 0 50,0'],
    P: [64, 'M0,100 V0 H40 A25,25 0 0 1 40,50 H0'],
    Q: [100, 'M50,0 A50,50 0 1 0 50,100 A50,50 0 1 0 50,0 M66,66 L100,100'],
    R: [68, 'M0,100 V0 H40 A25,25 0 0 1 40,50 H0 M36,50 L68,100'],
    S: [72, 'M72,0 H25 A25,25 0 0 0 25,50 H47 A25,25 0 0 1 47,100 H0'],
    T: [80, 'M0,0 H80 M40,0 V100'],
    U: [80, 'M0,0 V60 A40,40 0 0 0 80,60 V0'],
    V: [80, 'M0,0 L40,100 L80,0'],
    W: [124, 'M0,0 L31,100 L62,0 L93,100 L124,0'],
    X: [80, 'M0,0 L80,100 M80,0 L0,100'],
    Y: [80, 'M0,0 L40,52 L80,0 M40,52 V100'],
    Z: [74, 'M0,0 H74 L0,100 H74']
};
const plain = t => String(t).normalize('NFD').replace(/[̀-ͯ]/g, '').toUpperCase();

// SVG for a word in the geometric lettering: height in px, stroke in px, tracking as a fraction of the height.
function geoSvg(text, height, stroke, tracking) {
    const k = height / 100, sw = stroke / k, gap = tracking * 100;
    let x = 0, paths = '';
    for (const ch of plain(text)) {
        const g = GEO[ch];
        if (!g) { x += 50 + gap; continue; }
        paths += `<path transform="translate(${x.toFixed(1)} 0)" d="${g[1]}"/>`;
        x += g[0] + gap;
    }
    const w = Math.max(1, x - gap);
    const pad = sw / 2 + 1;
    return `<svg class="geo" viewBox="${-pad} ${-pad} ${w + pad * 2} ${100 + pad * 2}" width="${((w + pad * 2) * k).toFixed(1)}" height="${((100 + pad * 2) * k).toFixed(1)}"
        fill="none" stroke="currentColor" stroke-width="${sw.toFixed(2)}" stroke-linejoin="miter" stroke-miterlimit="1.6" stroke-linecap="butt">${paths}</svg>`;
}
// Re-draws an element's lettering only when its text changes.
function setGeo(el, text, height, stroke, tracking) {
    const key = `${text}|${height}|${stroke}|${tracking}`;
    if (el.dataset.geo === key) return;
    el.dataset.geo = key;
    el.innerHTML = geoSvg(text, height, stroke, tracking);
}

const dayName = (w, d, opts = { weekday: 'long' }) => d.toLocaleDateString(wLang(w), opts).replace('.', '');
const monthName = (w, d) => d.toLocaleDateString(wLang(w), { month: 'long' });
const cap = s => s.charAt(0).toUpperCase() + s.slice(1);

// Kanji for dates: 日曜日, 十一月, 三十日.
const KANJI_DIGITS = '〇一二三四五六七八九';
function kanjiNum(n) {
    if (n < 10) return KANJI_DIGITS[n];
    const t = Math.floor(n / 10), u = n % 10;
    return (t > 1 ? KANJI_DIGITS[t] : '') + '十' + (u ? KANJI_DIGITS[u] : '');
}
const kanjiDay = d => '日月火水木金土'[d.getDay()] + '曜日';

// 1. Día futurista: the day in the geometric lettering, the date and the time under it.
EXTRA_WIDGETS.push({
    key: 'geoday', cls: 'widget-geoday',
    build: () => `<div class="gd-word"></div><div class="gd-date"></div><div class="gd-time"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-geoday')) return;
    setGeo(el.querySelector('.gd-word'), dayName(w, now), 58, 4.5, 0.55);
    el.querySelector('.gd-date').textContent = `${now.getDate()} ${monthName(w, now).toUpperCase()}, ${now.getFullYear()}.`;
    el.querySelector('.gd-time').textContent = `- ${hhmm(w, now)} -`;
});

// 2. Día vertical: the day's letters one above the other, the date running down beside a hairline.
EXTRA_WIDGETS.push({
    key: 'geovert', cls: 'widget-geovert',
    build: () => `<div class="gv-letters"></div><div class="gv-line"></div><div class="gv-side"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-geovert')) return;
    const box = el.querySelector('.gv-letters'), day = plain(dayName(w, now));
    if (box.dataset.v !== day) {
        box.dataset.v = day;
        box.innerHTML = [...day].map(c => `<div>${geoSvg(c, 30, 3.2, 0)}</div>`).join('');
    }
    el.querySelector('.gv-side').textContent = `${now.getDate()} ${monthName(w, now).toUpperCase()} ${now.getFullYear()} — ${hhmm(w, now)}`;
});

// 3. Tategaki: Japanese vertical writing in a Mincho serif with a red seal.
EXTRA_WIDGETS.push({
    key: 'tategaki', cls: 'widget-tategaki',
    build: () => `<div class="tg-day"></div><div class="tg-date"></div><div class="tg-time"></div><div class="tg-seal">曜</div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-tategaki')) return;
    el.querySelector('.tg-day').textContent = kanjiDay(now);
    el.querySelector('.tg-date').textContent = `${kanjiNum(now.getMonth() + 1)}月${kanjiNum(now.getDate())}日`;
    el.querySelector('.tg-time').innerHTML = `<span>${String(now.getHours()).padStart(2, '0')}</span>時<span>${String(now.getMinutes()).padStart(2, '0')}</span>分`;
});

// 4. Revista: an editorial serif in italics over a huge outlined day number.
EXTRA_WIDGETS.push({
    key: 'magazine', cls: 'widget-magazine',
    build: () => `<div class="mg-num"></div><div class="mg-day"></div><div class="mg-rule"></div><div class="mg-meta"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-magazine')) return;
    el.querySelector('.mg-num').textContent = String(now.getDate()).padStart(2, '0');
    el.querySelector('.mg-day').textContent = `${cap(dayName(w, now))},`;
    el.querySelector('.mg-meta').textContent = `${monthName(w, now).toUpperCase()} · ${now.getFullYear()} · ${hhmm(w, now)}`;
});

// 5. Manuscrita: a handwritten greeting and date, the time in a hairline sans.
EXTRA_WIDGETS.push({
    key: 'handwrite', cls: 'widget-handwrite',
    build: () => `<div class="hw-hi"></div><svg class="hw-swash" viewBox="0 0 220 18"><path d="M4,12 C40,2 70,16 110,9 S180,2 216,10"/></svg><div class="hw-day"></div><div class="hw-time"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-handwrite')) return;
    const h = now.getHours();
    el.querySelector('.hw-hi').textContent = isEn(w) ? (h < 12 ? 'Good morning' : h < 19 ? 'Good afternoon' : 'Good evening') : (h < 12 ? 'Buenos días' : h < 19 ? 'Buenas tardes' : 'Buenas noches');
    el.querySelector('.hw-day').textContent = isEn(w) ? `${dayName(w, now)}, ${monthName(w, now)} ${now.getDate()}` : `${dayName(w, now)} ${now.getDate()} de ${monthName(w, now)}`;
    el.querySelector('.hw-time').textContent = hhmm(w, now);
});

// 6. Condensado: hours over minutes, huge and narrow, the day running up the side.
EXTRA_WIDGETS.push({
    key: 'condensed', cls: 'widget-condensed',
    build: () => `<div class="cd2-side"></div><div class="cd2-time"><div class="cd2-h"></div><div class="cd2-m"></div></div><div class="cd2-date"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-condensed')) return;
    const [hh, mm] = hhmm(w, now).replace(/\s?[AP]M/, '').split(':');
    el.querySelector('.cd2-h').textContent = hh;
    el.querySelector('.cd2-m').textContent = mm;
    el.querySelector('.cd2-side').textContent = dayName(w, now).toUpperCase();
    el.querySelector('.cd2-date').textContent = `${String(now.getDate()).padStart(2, '0')}.${String(now.getMonth() + 1).padStart(2, '0')}`;
});

// 7. Contorno: the day as an outline, the time solid across its middle.
EXTRA_WIDGETS.push({
    key: 'outlineday', cls: 'widget-outlineday',
    build: () => `<div class="ol-day"></div><div class="ol-time"></div><div class="ol-date"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-outlineday')) return;
    el.querySelector('.ol-day').textContent = dayName(w, now).toUpperCase();
    el.querySelector('.ol-time').textContent = hhmm(w, now);
    el.querySelector('.ol-date').textContent = `${now.getDate()} ${monthName(w, now).toUpperCase()} ${now.getFullYear()}`;
});

// 8. Hora en palabras: "son las / nueve / y cincuenta y dos / de la noche".
const ES_UNITS = ['cero', 'uno', 'dos', 'tres', 'cuatro', 'cinco', 'seis', 'siete', 'ocho', 'nueve', 'diez', 'once', 'doce', 'trece', 'catorce', 'quince',
    'dieciséis', 'diecisiete', 'dieciocho', 'diecinueve', 'veinte', 'veintiuno', 'veintidós', 'veintitrés', 'veinticuatro', 'veinticinco', 'veintiséis', 'veintisiete', 'veintiocho', 'veintinueve'];
const ES_TENS = { 3: 'treinta', 4: 'cuarenta', 5: 'cincuenta' };
const esNum = n => n < 30 ? ES_UNITS[n] : ES_TENS[Math.floor(n / 10)] + (n % 10 ? ' y ' + ES_UNITS[n % 10] : '');
const EN_UNITS = ['zero', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen'];
const EN_TENS = { 2: 'twenty', 3: 'thirty', 4: 'forty', 5: 'fifty' };
const enNum = n => n < 20 ? EN_UNITS[n] : EN_TENS[Math.floor(n / 10)] + (n % 10 ? '-' + EN_UNITS[n % 10] : '');
function timeInWords(w, d) {
    const h = d.getHours(), m = d.getMinutes(), h12 = h % 12 || 12;
    if (isEn(w)) {
        const part = h < 5 ? 'at night' : h < 12 ? 'in the morning' : h < 18 ? 'in the afternoon' : h < 21 ? 'in the evening' : 'at night';
        return ["it's", enNum(h12), m === 0 ? "o'clock" : (m < 10 ? 'oh ' : '') + enNum(m), part];
    }
    const part = h < 6 ? 'de la madrugada' : h < 12 ? 'de la mañana' : h < 20 ? 'de la tarde' : 'de la noche';
    const hour = h12 === 1 ? 'una' : esNum(h12);
    const mins = m === 0 ? 'en punto' : m === 15 ? 'y cuarto' : m === 30 ? 'y media' : 'y ' + esNum(m);
    return [h12 === 1 ? 'es la' : 'son las', hour, mins, part];
}
EXTRA_WIDGETS.push({
    key: 'timewords', cls: 'widget-timewords',
    build: () => `<div class="tw-a"></div><div class="tw-b"></div><div class="tw-c"></div><div class="tw-d"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-timewords')) return;
    const [a, b, c, d] = timeInWords(w, now);
    el.querySelector('.tw-a').textContent = a;
    el.querySelector('.tw-b').textContent = b;
    el.querySelector('.tw-c').textContent = c;
    el.querySelector('.tw-d').textContent = d;
});

// 9. Línea: one monospace line with the day's progress underneath.
EXTRA_WIDGETS.push({
    key: 'monoline', cls: 'widget-monoline',
    build: () => `<div class="ml-text"></div><div class="ml-bar"><i></i></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-monoline')) return;
    const day = dayName(w, now, { weekday: 'short' }).toUpperCase().slice(0, 3);
    const mon = now.toLocaleDateString(wLang(w), { month: 'short' }).replace('.', '').toUpperCase().slice(0, 3);
    el.querySelector('.ml-text').textContent = `${day} ${String(now.getDate()).padStart(2, '0')} ${mon} ── ${hhmm(w, now)}`;
    el.querySelector('.ml-bar i').style.width = `${((now.getHours() * 60 + now.getMinutes()) / 1440 * 100).toFixed(1)}%`;
});

// 10. Doble idioma: a huge faint kanji behind the day in the geometric lettering.
EXTRA_WIDGETS.push({
    key: 'bilingual', cls: 'widget-bilingual',
    build: () => `<div class="bl-kanji"></div><div class="bl-word"></div><div class="bl-date"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-bilingual')) return;
    el.querySelector('.bl-kanji').textContent = kanjiDay(now);
    setGeo(el.querySelector('.bl-word'), dayName(w, now), 40, 3, 0.5);
    el.querySelector('.bl-date').textContent = `${String(now.getDate()).padStart(2, '0')} · ${String(now.getMonth() + 1).padStart(2, '0')} · ${now.getFullYear()} — ${hhmm(w, now)}`;
});

// 11. Fecha en bloque: the day number huge, the month, the day and the time stacked beside a hairline.
EXTRA_WIDGETS.push({
    key: 'dateblock', cls: 'widget-dateblock',
    build: () => `<div class="db-num"></div><div class="db-line"></div><div class="db-stack"><b class="db-month"></b><span class="db-day"></span><span class="db-time"></span></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-dateblock')) return;
    el.querySelector('.db-num').textContent = String(now.getDate()).padStart(2, '0');
    el.querySelector('.db-month').textContent = monthName(w, now).toUpperCase();
    el.querySelector('.db-day').textContent = dayName(w, now).toUpperCase();
    el.querySelector('.db-time').textContent = hhmm(w, now);
});

// 12. Círculo: the date written around a slowly turning ring, the time in the middle.
EXTRA_WIDGETS.push({
    key: 'textring', cls: 'widget-textring',
    build: () => `<svg class="tr-svg" viewBox="0 0 240 240"><defs><path id="trPath" d="M120,120 m-96,0 a96,96 0 1,1 192,0 a96,96 0 1,1 -192,0"/></defs>
        <g class="tr-spin"><text><textPath href="#trPath" class="tr-text" textLength="596" lengthAdjust="spacing"></textPath></text></g><circle cx="120" cy="120" r="78" class="tr-inner"/></svg>
        <div class="tr-center"><div class="tr-time"></div><div class="tr-sub"></div></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-textring')) return;
    const label = `${dayName(w, now).toUpperCase()} • ${now.getDate()} ${monthName(w, now).toUpperCase()} ${now.getFullYear()} • `;
    const t = el.querySelector('.tr-text');
    // Twice around the ring, stretched to fit it exactly (textLength) so the ends never overlap.
    if (t.dataset.v !== label) { t.dataset.v = label; t.textContent = label.repeat(label.length > 34 ? 1 : 2); }
    el.querySelector('.tr-time').textContent = hhmm(w, now);
    el.querySelector('.tr-sub').textContent = riceGreeting(w, now.getHours()).toUpperCase();
});

// 13. Saludo futurista: hairline, greeting, the short day in heavy geometric lettering, date, time, hairline.
EXTRA_WIDGETS.push({
    key: 'geogreet', cls: 'widget-geogreet',
    build: () => `<div class="gg-line"></div><div class="gg-hi"></div><div class="gg-day"></div><div class="gg-date"></div><div class="gg-time"></div><div class="gg-line"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-geogreet')) return;
    const h = now.getHours();
    el.querySelector('.gg-hi').innerHTML = isEn(w)
        ? `GOOD<br>${h < 12 ? 'MORNING' : h < 19 ? 'AFTERNOON' : 'EVENING'}`
        : `${h < 12 ? 'BUENOS<br>DÍAS' : h < 19 ? 'BUENAS<br>TARDES' : 'BUENAS<br>NOCHES'}`;
    setGeo(el.querySelector('.gg-day'), plain(dayName(w, now)).slice(0, 3), 42, 8.5, 0.18);
    el.querySelector('.gg-date').textContent = `${String(now.getDate()).padStart(2, '0')} ${monthName(w, now).toUpperCase()}`;
    el.querySelector('.gg-time').textContent = hhmm(w, now);
});

// ---------- Calm set: solid colour pairs and mixed type (no glow, no gradients) ----------
const shortDay = (w, d) => d.toLocaleDateString(wLang(w), { weekday: 'short' }).replace('.', '');
const longDay = (w, d) => d.toLocaleDateString(wLang(w), { weekday: 'long' });
const longMonth = (w, d) => d.toLocaleDateString(wLang(w), { month: 'long' });

// Tarjeta de papel: the day's number in a serif on warm paper, the weekday in spaced sans, the time in mono.
EXTRA_WIDGETS.push({
    key: 'papercard', cls: 'widget-papercard',
    build: () => `<div class="pc-top"><span class="pc-wd"></span><span class="pc-dot"></span></div><div class="pc-num"></div><div class="pc-month"></div><div class="pc-rule"></div><div class="pc-time"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-papercard')) return;
    el.querySelector('.pc-wd').textContent = longDay(w, now).toUpperCase();
    el.querySelector('.pc-num').textContent = String(now.getDate());
    el.querySelector('.pc-month').textContent = `${cap(longMonth(w, now))} ${now.getFullYear()}`;
    el.querySelector('.pc-time').textContent = hhmm(w, now);
});

// Bloques: hours and minutes in solid blocks (slate, clay) and the weekday in a mustard tab.
EXTRA_WIDGETS.push({
    key: 'blocks', cls: 'widget-blocks',
    build: () => `<div class="bk-h"></div><div class="bk-m"></div><div class="bk-d"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-blocks')) return;
    const [hh, mm] = hhmm(w, now).replace(/\s?[AP]M/, '').split(':');
    el.querySelector('.bk-h').textContent = hh;
    el.querySelector('.bk-m').textContent = mm;
    el.querySelector('.bk-d').textContent = `${shortDay(w, now).toUpperCase()} ${now.getDate()}`;
});

// Clima sereno: a big light temperature, the sky in words and the place, on deep teal-grey.
EXTRA_WIDGETS.push({
    key: 'calmweather', cls: 'widget-calmweather',
    build: () => `<div class="cw-place"></div><div class="cw-temp"></div><div class="cw-line"></div><div class="cw-desc"></div>`
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-calmweather')) return;
    const t = weatherText(w);
    el.querySelector('.cw-temp').textContent = t.temp;
    el.querySelector('.cw-desc').textContent = t.desc;
    const wx = getWeather(w);
    el.querySelector('.cw-place').textContent = (wx && wx.place) || (w.CityName && w.CityName !== 'Local' ? w.CityName : (isEn(w) ? 'Weather' : 'El tiempo'));
});

// Vinilo: a record that turns while music plays, the cover on its label, title in serif and artist in sans.
EXTRA_WIDGETS.push({
    key: 'vinyl', cls: 'widget-vinyl',
    build: () => {
        let grooves = '';
        for (let r = 30; r <= 58; r += 4) grooves += `<circle cx="60" cy="60" r="${r}"/>`;
        return `<div class="vn-disc"><svg viewBox="0 0 120 120"><circle cx="60" cy="60" r="59" class="vn-body"/><g class="vn-grooves">${grooves}</g></svg><div class="vn-label"></div></div>
            <div class="vn-meta"><div class="vn-title"></div><div class="vn-artist"></div>
            <div class="vn-ctl"><button data-media="prev" title="Anterior">⏮</button><button class="vn-play" data-media="playpause" title="Reproducir / pausar">▶</button><button data-media="next" title="Siguiente">⏭</button></div></div>`;
    }
});
widgetUpdaters.push((el, w) => {
    if (!el.classList.contains('widget-vinyl')) return;
    const m = liveData.media;
    el.querySelector('.vn-title').textContent = m && m.Title ? m.Title : (isEn(w) ? 'Nothing playing' : 'Sin música');
    el.querySelector('.vn-artist').textContent = m && m.Artist ? m.Artist : (isEn(w) ? 'Play something in any app' : 'Pon algo en cualquier app');
    el.querySelector('.vn-play').textContent = m && m.Playing ? '⏸' : '▶';
    el.classList.toggle('playing', !!(m && m.Playing));
    const art = m && m.Art ? `url("${m.Art}")` : '';
    const label = el.querySelector('.vn-label');
    if (label.style.backgroundImage !== art) label.style.backgroundImage = art;
});

// Regla del día: the 24 hours as a ruler with a marker at now, the time above and what is left of the day.
EXTRA_WIDGETS.push({
    key: 'dayruler', cls: 'widget-dayruler',
    build: () => {
        let ticks = '';
        for (let h = 0; h <= 24; h++) ticks += `<i class="${h % 6 === 0 ? 'big' : ''}" style="left:${(h / 24) * 100}%"></i>`;
        return `<div class="dr-head"><span class="dr-time"></span><span class="dr-left"></span></div>
            <div class="dr-ruler">${ticks}<b class="dr-mark"></b></div>
            <div class="dr-labels"><span>00</span><span>06</span><span>12</span><span>18</span><span>24</span></div>`;
    }
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-dayruler')) return;
    const mins = now.getHours() * 60 + now.getMinutes();
    const left = 24 * 60 - mins;
    el.querySelector('.dr-time').textContent = hhmm(w, now);
    el.querySelector('.dr-left').textContent = isEn(w) ? `${Math.floor(left / 60)} h ${left % 60} min left` : `quedan ${Math.floor(left / 60)} h ${left % 60} min`;
    el.querySelector('.dr-mark').style.left = `${(mins / 1440) * 100}%`;
});

// Semana serif: the month in an italic serif and the week, today in a solid sand circle.
EXTRA_WIDGETS.push({
    key: 'serifweek', cls: 'widget-serifweek',
    build: () => `<div class="sw-month"></div><div class="sw-days"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-serifweek')) return;
    el.querySelector('.sw-month').textContent = `${cap(longMonth(w, now))}`;
    const key = now.toDateString();
    const box = el.querySelector('.sw-days');
    if (box.dataset.day === key) return;
    box.dataset.day = key;
    const monday = new Date(now);
    monday.setDate(now.getDate() - ((now.getDay() + 6) % 7));
    let html = '';
    for (let i = 0; i < 7; i++) {
        const d = new Date(monday);
        d.setDate(monday.getDate() + i);
        const today = d.toDateString() === key;
        html += `<div class="sw-day${today ? ' today' : ''}"><span>${shortDay(w, d).slice(0, 2).toUpperCase()}</span><b>${d.getDate()}</b></div>`;
    }
    box.innerHTML = html;
});

// ---------- Pastel set: soft tiles in dusty rose, sand and sage. Original drawings, Windows fonts only. ----------

// Fecha Rosa: the month in script over a big serif day number.
EXTRA_WIDGETS.push({
    key: 'pastelday', cls: 'widget-pastelday',
    build: () => `<div class="pd-month"></div><div class="pd-num"></div><div class="pd-day"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-pastelday')) return;
    el.querySelector('.pd-month').textContent = cap(monthName(w, now));
    el.querySelector('.pd-num').textContent = String(now.getDate());
    el.querySelector('.pd-day').textContent = cap(dayName(w, now));
});

// Frase Bonita: a sprig of leaves and a kind phrase that changes every day.
const LOVELY = {
    es: [['Que tengas un', 'lindo', 'día'], ['Hoy es un', 'buen', 'día'], ['Respira', 'hondo', 'y sonríe'], ['Paso a', 'paso', 'se llega'],
        ['Tú puedes', 'con', 'todo'], ['Haz algo', 'bonito', 'hoy'], ['Todo va a', 'salir', 'bien']],
    en: [['Such a', 'lovely', 'day'], ['Today is a', 'good', 'day'], ['Breathe', 'deep', 'and smile'], ['Step by', 'step', 'you get there'],
        ['You can', 'do', 'it all'], ['Make something', 'lovely', 'today'], ['It will all', 'turn out', 'fine']]
};
EXTRA_WIDGETS.push({
    key: 'lovelyday', cls: 'widget-lovelyday',
    build: () => `<svg class="ld-leaf" viewBox="0 0 120 120"><ellipse cx="56" cy="74" rx="40" ry="30" class="ld-blob"/><ellipse cx="38" cy="46" rx="22" ry="18" class="ld-blob2"/>
        <path class="ld-stem" d="M30 112 C48 86 60 58 92 14"/>
        <g class="ld-leaves"><path d="M44 88 C28 84 20 70 24 60 C36 64 44 74 44 88Z"/><path d="M50 78 C64 80 74 70 74 58 C60 58 52 66 50 78Z"/>
        <path d="M60 62 C46 56 42 42 46 32 C58 38 62 48 60 62Z"/><path d="M66 52 C80 54 88 44 88 34 C76 34 68 40 66 52Z"/><path d="M76 36 C68 28 70 16 76 10 C84 18 82 28 76 36Z"/></g></svg>
        <div class="ld-text"><span class="ld-a"></span><b class="ld-b"></b><span class="ld-c"></span></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-lovelyday')) return;
    const list = LOVELY[isEn(w) ? 'en' : 'es'];
    const [a, b, c] = list[Math.floor(now.getTime() / 86400000) % list.length];
    el.querySelector('.ld-a').textContent = a;
    el.querySelector('.ld-b').textContent = cap(b);
    el.querySelector('.ld-c').textContent = c;
});

// Reloj Pastel: the time in a soft serif on a sand tile, the date in small capitals.
EXTRA_WIDGETS.push({
    key: 'pastelclock', cls: 'widget-pastelclock',
    build: () => `<div class="pc-time"></div><div class="pc-rule"></div><div class="pc-date"></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-pastelclock')) return;
    el.querySelector('.pc-time').textContent = hhmm(w, now);
    el.querySelector('.pc-date').textContent = `${dayName(w, now)} · ${now.getDate()} ${monthName(w, now)}`.toUpperCase();
});

// ---------- Anime set: original scenes drawn with SVG and CSS (no characters or art from any series). ----------

// Cielo Anime: the sky of the hour (dawn, day, sunset, night), clouds drifting, stars at night, the time and a greeting.
function skyPhase(h) { return h < 5 ? 'night' : h < 8 ? 'dawn' : h < 17 ? 'day' : h < 20 ? 'dusk' : 'night'; }
EXTRA_WIDGETS.push({
    key: 'animesky', cls: 'widget-animesky',
    build: () => `<div class="as-sky"><div class="as-stars"></div><div class="as-sun"></div>
        <div class="as-cloud c1"></div><div class="as-cloud c2"></div><div class="as-cloud c3"></div>
        <svg class="as-hills" viewBox="0 0 320 70" preserveAspectRatio="none"><path class="h1" d="M0 40 C60 10 110 30 160 26 S260 6 320 30 V70 H0Z"/><path class="h2" d="M0 56 C70 34 130 52 190 44 S280 36 320 48 V70 H0Z"/></svg></div>
        <div class="as-info"><div class="as-time"></div><div class="as-jp"></div><div class="as-date"></div></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-animesky')) return;
    const h = now.getHours(), phase = skyPhase(h);
    if (el.dataset.sky !== phase) {
        el.classList.remove('sky-night', 'sky-dawn', 'sky-day', 'sky-dusk');
        el.classList.add('sky-' + phase);
        el.dataset.sky = phase;
    }
    el.querySelector('.as-time').textContent = hhmm(w, now);
    el.querySelector('.as-jp').textContent = h < 5 ? 'おやすみ' : h < 11 ? 'おはよう' : h < 18 ? 'こんにちは' : 'こんばんは';
    el.querySelector('.as-date').textContent = `${kanjiNum(now.getMonth() + 1)}月${kanjiNum(now.getDate())}日 · ${kanjiDay(now)}`;
});

// Sakura: petals falling over a night card, the time and the date in Japanese.
EXTRA_WIDGETS.push({
    key: 'sakura', cls: 'widget-sakura',
    build: () => {
        let petals = '';
        for (let i = 0; i < 14; i++)
            petals += `<i style="left:${(i * 37) % 100}%;animation-delay:${-(i * 0.73).toFixed(2)}s;animation-duration:${(6 + (i * 1.7) % 5).toFixed(1)}s;--s:${(0.6 + (i % 4) * 0.18).toFixed(2)};--d:${(i % 2 ? 1 : -1) * (18 + (i * 13) % 30)}px"></i>`;
        return `<div class="sk-petals">${petals}</div><svg class="sk-branch" viewBox="0 0 200 90"><path d="M200 8 C150 14 120 30 92 22 C70 16 52 26 30 44" />
            <g class="sk-flowers"><circle cx="150" cy="14" r="7"/><circle cx="118" cy="27" r="6"/><circle cx="92" cy="22" r="8"/><circle cx="64" cy="26" r="5"/><circle cx="40" cy="38" r="6"/><circle cx="170" cy="10" r="5"/></g></svg>
            <div class="sk-time"></div><div class="sk-date"></div>`;
    }
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-sakura')) return;
    el.querySelector('.sk-time').textContent = hhmm(w, now);
    el.querySelector('.sk-date').textContent = `${kanjiNum(now.getMonth() + 1)}月${kanjiNum(now.getDate())}日 ${kanjiDay(now)}`;
});

// Viñeta Manga: a manga panel with screentone and speed lines, the time shouted in a speech bubble.
const MANGA_SFX = ['ドキドキ', 'ゴゴゴ', 'キラキラ', 'ワクワク', 'ドン!', 'シーン'];
EXTRA_WIDGETS.push({
    key: 'mangapanel', cls: 'widget-mangapanel',
    build: () => {
        let lines = '';
        for (let i = 0; i < 36; i++) {
            const a = i / 36 * Math.PI * 2, r1 = 70 + (i * 7) % 22;
            lines += `<line x1="${(160 + Math.cos(a) * r1).toFixed(1)}" y1="${(95 + Math.sin(a) * r1 * 0.62).toFixed(1)}" x2="${(160 + Math.cos(a) * 220).toFixed(1)}" y2="${(95 + Math.sin(a) * 140).toFixed(1)}" style="stroke-width:${1 + (i % 3)}"/>`;
        }
        return `<svg class="mp-lines" viewBox="0 0 320 190" preserveAspectRatio="none">${lines}</svg><div class="mp-tone"></div>
            <div class="mp-bubble"><div class="mp-say"></div><div class="mp-time"></div></div><div class="mp-sfx"></div><div class="mp-date"></div>`;
    }
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-mangapanel')) return;
    el.querySelector('.mp-say').textContent = isEn(w) ? "It's already" : '¡Ya son las';
    el.querySelector('.mp-time').textContent = hhmm(w, now) + '!';
    el.querySelector('.mp-sfx').textContent = MANGA_SFX[now.getHours() % MANGA_SFX.length];
    el.querySelector('.mp-date').textContent = `${cap(dayName(w, now))} ${now.getDate()}`;
});

// Gato Neko: a cat sitting on top of the clock; it blinks and sways its tail, and sleeps at night.
EXTRA_WIDGETS.push({
    key: 'nekoclock', cls: 'widget-nekoclock',
    build: () => `<svg class="nk-cat" viewBox="0 0 120 92">
        <path class="nk-tail" d="M86 80 C108 78 114 58 104 44 C100 38 94 40 96 46 C102 58 98 70 84 72Z"/>
        <path class="nk-body" d="M30 92 C26 66 34 50 48 46 L44 22 L56 34 C60 33 66 33 70 34 L82 22 L78 46 C92 50 98 66 92 92Z"/>
        <g class="nk-eyes"><ellipse cx="53" cy="56" rx="4" ry="5"/><ellipse cx="73" cy="56" rx="4" ry="5"/></g>
        <g class="nk-sleep"><path d="M48 57 Q53 61 58 57"/><path d="M68 57 Q73 61 78 57"/></g>
        <path class="nk-nose" d="M60 63 L66 63 L63 66Z"/><path class="nk-mouth" d="M63 66 Q60 70 57 68 M63 66 Q66 70 69 68"/>
        <g class="nk-blush"><ellipse cx="47" cy="66" rx="5" ry="2.5"/><ellipse cx="79" cy="66" rx="5" ry="2.5"/></g></svg>
        <div class="nk-card"><div class="nk-time"></div><div class="nk-date"></div><span class="nk-zz">z z</span></div>`
});
widgetUpdaters.push((el, w, now) => {
    if (!el.classList.contains('widget-nekoclock')) return;
    const h = now.getHours();
    el.classList.toggle('asleep', h >= 23 || h < 6);
    el.querySelector('.nk-time').textContent = hhmm(w, now);
    el.querySelector('.nk-date').textContent = `${cap(dayName(w, now))}, ${now.getDate()} ${monthName(w, now)}`;
});
