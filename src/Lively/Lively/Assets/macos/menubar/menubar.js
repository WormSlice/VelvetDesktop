'use strict';

window.onerror = (msg, url, line, col) => post({ action: 'js_error', error: `${msg} at ${line}:${col}` });

const ICONS = 'https://macos.wallpaperly/icons/status/';
const $ = id => document.getElementById(id);

let openBtn = null;

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

function setSym(el, name) { el.style.setProperty('--img', `url("${ICONS}${name}.svg")`); }

// Menus and Control Center open in a separate Liquid Glass panel window (real blur, rounded corners).
function openPanel(btn) {
    if (openBtn) openBtn.classList.remove('open');
    openBtn = btn;
    btn.classList.add('open');
    const r = btn.getBoundingClientRect();
    const name = btn.dataset.menu;
    post({ action: 'openPanel', kind: name === 'cc' ? 'cc' : 'menu', menu: name, x: r.left, y: r.bottom, right: r.right });
}

function clearOpen() {
    if (openBtn) openBtn.classList.remove('open');
    openBtn = null;
}

document.querySelectorAll('.mb[data-menu]').forEach(btn => {
    // The host decides open vs close (the click may already have closed the panel by deactivating it).
    btn.addEventListener('mousedown', e => {
        e.stopPropagation();
        // Velvet Desktop: the logo opens our launcher instead of the system menu.
        if (btn.classList.contains('logo') && document.body.classList.contains('skin-desk')) {
            post({ action: 'launcher' });
            return;
        }
        openPanel(btn);
    });
    // Like macOS: with a menu open, hovering another title switches to it.
    btn.addEventListener('mouseenter', () => {
        if (openBtn && openBtn !== btn && btn.dataset.menu !== 'cc' && openBtn.dataset.menu !== 'cc') openPanel(btn);
    });
});
$('spotBtn').onclick = () => post({ action: 'spotlight' });
$('overflowBtn').onclick = () => post({ action: 'trayOverflow' });
document.addEventListener('contextmenu', e => e.preventDefault());

function reportShapes() {
    requestAnimationFrame(() => {
        // Velvet Desktop: only the islands are part of the window, clicks between them reach the desktop.
        const shapes = document.body.classList.contains('skin-desk')
            ? [...document.querySelectorAll('.isl')].filter(el => el.offsetWidth).map(el => {
                const r = el.getBoundingClientRect();
                // The tab plus its shoulders, flush with the top edge.
                return { x: r.left - 10, y: 0, w: r.width + 20, h: r.bottom, r: 0 };
            })
            : [{ x: 0, y: 0, w: window.innerWidth, h: $('bar').offsetHeight, r: 0 }];
        post({ action: 'shapes', shapes });
    });
}
window.addEventListener('resize', reportShapes);

// ---------- Clock (macOS format: "lun 27 oct 14:25") ----------
function tick() {
    const d = new Date();
    const day = d.toLocaleDateString('es-ES', { weekday: 'short' }).replace('.', '');
    const date = `${day} ${d.getDate()} ${d.toLocaleDateString('es-ES', { month: 'short' }).replace('.', '')}`;
    const time = d.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    $('clock').textContent = `${date}  ${time}`;
}
setInterval(tick, 1000);
tick();

// ---------- Host ----------
// Workspaces (Velvet Desktop): one pill per Windows virtual desktop; clicking switches, + adds one.
function renderWorkspaces(count, current) {
    const ws = $('ws');
    ws.textContent = '';
    for (let i = 0; i < Math.max(1, count || 1); i++) {
        const b = document.createElement('button');
        b.title = `Escritorio ${i + 1}`;
        b.textContent = i + 1;
        b.classList.toggle('on', i === (current || 0));
        b.onclick = () => post({ action: 'workspace', index: i });
        ws.append(b);
    }
    const add = document.createElement('button');
    add.className = 'add';
    add.title = 'Nuevo escritorio';
    add.textContent = '+';
    add.onclick = () => post({ action: 'workspace', add: true });
    ws.append(add);
    reportShapes();
}

function renderState(s) {
    $('appName').textContent = s.app || 'Escritorio';
    if (s.battery === null || s.battery === undefined) {
        $('batBtn').classList.add('hidden');
    } else {
        $('batBtn').classList.remove('hidden');
        $('batPct').textContent = `${s.battery}%`;
        const step = Math.min(90, Math.max(10, Math.round(s.battery / 10) * 10));
        const charging = s.charging && [10, 30, 70, 90].includes(step);
        setSym($('batIcon'), s.battery >= 95 ? `battery-full${s.charging ? '-charging' : ''}-symbolic` : `battery-level-${step}${charging ? '-charging' : ''}-symbolic`);
    }
    setSym($('wifiIcon'), !s.online ? 'network-wireless-offline-symbolic' : (s.wifi ? 'network-wireless-symbolic' : 'network-wired-symbolic'));
}

function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;
    if (data.action === 'style') {
        // GlassOS: tahoe-light / tahoe-dark. Velvet Desktop: desk-<palette>[:<accent>] (hypr.css).
        const style = data.state.style || '';
        const desk = style.startsWith('desk-');
        const [pal, acc] = desk ? style.slice(5).split(':') : [];
        const dark = desk ? pal !== 'blanco' : style === 'tahoe-dark';
        document.body.className = document.body.className.replace(/\b(pal|acc)-\S+/g, '').trim();
        document.body.classList.toggle('tahoe-dark', dark);
        document.body.classList.toggle('tahoe-light', !dark);
        document.body.classList.toggle('skin-desk', desk);
        if (desk) { document.body.classList.add(`pal-${pal || 'negro'}`); if (acc) document.body.classList.add(`acc-${acc}`); }
        // Our islands are flat palette colour; GlassOS is one strip of Liquid Glass.
        desk ? LiquidGlass.detach($('bar')) : LiquidGlass.attach($('bar'), { wallpaper: true });
        reportShapes();
    } else if (data.action === 'state') {
        renderState(data.state);
    } else if (data.action === 'frames') {
        LiquidGlass.setLiveRegions(data.state || []);
    } else if (data.action === 'workspaces') {
        renderWorkspaces(data.state.count, data.state.current);
    } else if (data.action === 'panelClosed') {
        clearOpen();
    } else if (data.action === 'wallpaper') {
        LiquidGlass.setWallpaper(data.state);
        // Text and icons of the bar follow what is behind it (not the light / dark theme): black over a light
        // wallpaper, white over a dark one.
        const lum = data.state && typeof data.state.topLum === 'number' ? data.state.topLum : null;
        document.body.classList.toggle('bar-on-light', lum !== null && lum >= 0.55);
        document.body.classList.toggle('bar-on-dark', lum !== null && lum < 0.55);
    }
}

// "Cristal en vivo": tell the host where the glass is (it captures what is behind it) and take its frames.
let lastGlassRects = '';
setInterval(() => {
    const rects = JSON.stringify(LiquidGlass.glassRects());
    if (rects === lastGlassRects) return;
    lastGlassRects = rects;
    post({ action: 'glass_rects', rects: JSON.parse(rects) });
}, 400);

// The whole bar is one strip of Liquid Glass over the wallpaper.
LiquidGlass.attach($('bar'), { wallpaper: true });

if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
