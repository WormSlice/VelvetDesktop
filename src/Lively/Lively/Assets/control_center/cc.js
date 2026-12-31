'use strict';

window.onerror = (msg, url, line, col) => post({ action: 'js_error', error: `${msg} at ${line}:${col}` });

const $ = id => document.getElementById(id);
const panel = $('panel');

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

// Theme = look (t-), control layout (l-) and opening animation (a-). Glass themes refract what is behind.
const THEMES = {
    'liquid glass': 't-glass l-grid a-rise',
    'liquid glass burbujas': 't-glass l-bubbles a-bloom',
    'mosaico': 't-glass l-bento a-bloom',
    'velvet': 't-velvet l-bento a-rise',
    'grafito': 't-graphite l-grid a-rise',
    'sencillo oscuro': 't-dark l-grid a-fade',
    'sencillo claro': 't-light l-grid a-fade',
    'lista compacta': 't-dark l-list a-slide',
    'panel lateral': 't-glass l-list l-side a-slide'
};
let theme = 'liquid glass';
const glassy = () => document.body.classList.contains('t-glass');

// Wi-Fi and Bluetooth switch the radios; the rest open the Windows page or tool for it.
const TOGGLES = [
    { id: 'wifi', g: '', name: 'Wi-Fi', op: 'wifi' },
    { id: 'bt', g: '', name: 'Bluetooth', op: 'bluetooth' },
    { id: 'air', g: '', name: 'Modo avión', open: 'ms-settings:network-airplanemode' },
    { id: 'saver', g: '', name: 'Ahorro de energía', open: 'ms-settings:batterysaver' },
    { id: 'night', g: '', name: 'Luz nocturna', open: 'ms-settings:nightlight' },
    { id: 'access', g: '', name: 'Accesibilidad', open: 'ms-settings:easeofaccess' },
    { id: 'project', g: '', name: 'Proyectar', open: 'ms-settings-displays-topology:projection' },
    { id: 'shot', g: '', name: 'Captura', open: 'ms-screenclip:' },
    { id: 'notif', g: '', name: 'Notificaciones', open: 'ms-actioncenter:' }
];

for (const t of TOGGLES) {
    const b = document.createElement('button');
    b.className = 'toggle';
    b.id = t.id;
    b.innerHTML = '<span class="ico"></span><span class="txt"><b></b><small></small></span>';
    b.querySelector('.ico').textContent = t.g;
    b.querySelector('b').textContent = t.name;
    b.setAttribute('aria-label', t.name);
    b.onclick = () => t.op ? post({ action: 'cc', op: t.op }) : post({ action: 'open', target: t.open });
    $('toggles').append(b);
}
$('gear').onclick = () => post({ action: 'open', target: 'ms-settings:' });
$('volIco').onclick = () => post({ action: 'open', target: 'ms-settings:sound' });
$('brightIco').onclick = () => post({ action: 'open', target: 'ms-settings:display' });
$('prev').onclick = () => post({ action: 'cc', op: 'prev' });
$('play').onclick = () => post({ action: 'cc', op: 'playpause' });
$('next').onclick = () => post({ action: 'cc', op: 'next' });

// Sliders: pointer drag on a plain track (0-100).
function setTrack(el, v) {
    el.dataset.value = v;
    el.querySelector('.fill').style.width = `${v}%`;
    el.setAttribute('aria-valuenow', v);
}
const timers = {};
for (const el of document.querySelectorAll('.track')) {
    const op = el.dataset.op;
    const update = e => {
        if (el.classList.contains('disabled')) return;
        const r = el.getBoundingClientRect();
        const value = Math.round(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * 100);
        setTrack(el, value);
        if (op === 'volume') $('volIco').textContent = volGlyph(value, false);
        clearTimeout(timers[op]);
        timers[op] = setTimeout(() => post({ action: 'cc', op, value }), 30);
    };
    el.addEventListener('pointerdown', e => { el.setPointerCapture(e.pointerId); update(e); });
    el.addEventListener('pointermove', e => { if (el.hasPointerCapture(e.pointerId)) update(e); });
}

const volGlyph = (v, muted) => muted || v === 0 ? '' : v < 34 ? '' : v < 67 ? '' : '';

function setToggle(id, on, state) {
    $(id).classList.toggle('on', !!on);
    $(id).querySelector('small').textContent = state || '';
}

function render(s, battery) {
    if (battery !== undefined) {
        $('battery').textContent = battery ? `${battery.charging ? '' : ''}  ${battery.percent}%` : '';
    }
    if (!s) return;
    setToggle('wifi', s.WifiOn || s.WifiName, s.WifiName || (s.WifiOn ? 'Activado' : 'Desactivado'));
    setToggle('bt', s.BtOn, s.BtOn === null ? 'No disponible' : (s.BtOn ? 'Activado' : 'Desactivado'));
    const noBright = s.Brightness === null || s.Brightness === undefined;
    $('bright').classList.toggle('disabled', noBright);
    $('bright').parentElement.classList.toggle('hidden', noBright); // desktop monitors: no brightness control
    if (!noBright) setTrack($('bright'), s.Brightness);
    if (s.Volume !== null && s.Volume !== undefined) {
        setTrack($('vol'), s.Volume);
        $('volIco').textContent = volGlyph(s.Volume, s.Muted);
    }
    $('media').classList.toggle('idle', !s.Title);
    $('title').textContent = s.Title || 'No se está reproduciendo nada';
    $('artist').textContent = s.Artist || '';
    $('art').style.backgroundImage = s.Art ? `url("${s.Art}")` : '';
    $('play').textContent = s.Playing ? '' : '';
}

// ---------- Glass: each block is a lens over its slice of what is behind (live frames from the host) ----------
function applyGlass() {
    for (const el of panel.querySelectorAll('.block')) {
        if (glassy() || document.body.classList.contains('l-side')) LiquidGlass.attach(el, { wallpaper: true });
        else LiquidGlass.detach(el);
    }
    // Plain themes: one frosted sheet for the whole panel.
    if (glassy()) LiquidGlass.detach(panel); else LiquidGlass.attach(panel, { wallpaper: true });
    LiquidGlass.refresh();
}

function applyBehind(b) {
    if (!b) return Promise.resolve();
    document.body.classList.toggle('on-light', !!b.light);
    LiquidGlass.setWallpaper({ url: b.url, x: 0, y: 0, w: b.w, h: b.h });
    const img = new Image();
    img.src = b.url;
    return img.decode().catch(() => { });
}

function open() {
    panel.classList.remove('shown');
    void panel.offsetWidth;
    panel.classList.add('shown');
    LiquidGlass.refresh();
    setTimeout(() => LiquidGlass.refresh(), 600); // after the opening animation
}

// Clicking around the panel (transparent part of the window) closes it, like clicking outside.
document.addEventListener('pointerdown', e => { if (!panel.contains(e.target)) post({ action: 'hide' }); });
document.addEventListener('keydown', e => { if (e.key === 'Escape') post({ action: 'hide' }); });
document.addEventListener('contextmenu', e => e.preventDefault());

function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;
    const s = data.state || {};
    if (data.action === 'show') {
        LiquidGlass.liveBackdrop(false);
        theme = (s.theme || theme).toLowerCase();
        document.body.className = THEMES[theme] || THEMES['liquid glass'];
        // Taskbar side the panel opens from, and where along it (next to what was clicked).
        document.body.classList.add(`e-${s.edge || 'bottom'}`, `al-${s.align || 'center'}`);
        panel.classList.remove('shown');
        const loaded = applyBehind(data.behind);
        applyGlass();
        render(s.cc, s.battery);
        loaded.then(() => post({ action: 'presented' }));
    } else if (data.action === 'visible') {
        post({ action: 'live', on: true });
        open();
    } else if (data.action === 'frame') {
        LiquidGlass.setLiveFrame(data.src);
    } else if (data.action === 'render') {
        render(s.cc, s.battery);
    } else if (data.action === 'hidden') {
        panel.classList.remove('shown');
    }
}

if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
