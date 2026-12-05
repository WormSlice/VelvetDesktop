'use strict';

// Dynamic Island. One black shape, several states; the host sends what is playing, notifications and volume /
// charging changes, and cuts the window to the shapes on screen (clicks around them reach the windows below).
//   idle   the time                      mini   cover + beat while something plays
//   player full controls (hover, music)  home   time, date and quick actions (hover, no music)
//   notify a notification (5 s)          osd    volume / charging (1.6 s)
// Beside it, up to four pods a side (app drawer, song list, photo) open on hover with the same spring, either
// floating apart or joined to the island as one bar.
window.onerror = (msg, url, line, col) => post({ action: 'js_error', error: `${msg} at ${line}:${col}` });

const $ = id => document.getElementById(id);
const frame = $('frame'), island = $('island'), podsEl = $('pods');
const SIZES = { idle: [190, 34, 17], mini: [250, 34, 17], player: [420, 172, 34], home: [430, 104, 30], notify: [440, 84, 28], osd: [330, 46, 23] };
const SHOULDER = 14;
const BAR = 34;          // height of the resting island and of a closed pod
const POD_W = 44;
const MORPH_MS = 620;    // the 560 ms spring and a little margin

let media = null, hover = false, overlay = null, shown = null;
let leaveTimer = 0, overlayTimer = 0;
const queue = [];
let pods = [], joined = false, podsKey = '', lastBadge = 0;
// Hidden by its small button (remembered on this PC): only the button stays.
let islandHidden = (() => { try { return localStorage.getItem('island-hidden') === '1'; } catch { return false; } })();
const hideBtn = $('hide');

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
}
const svg = (path, cls) => `<svg${cls ? ` class="${cls}"` : ''} viewBox="0 0 24 24">${path}</svg>`;
const ICON = {
    grid: '<path d="M4 4h7v7H4zm9 0h7v7h-7zM4 13h7v7H4zm9 0h7v7h-7z"/>',
    app: '<rect x="4" y="4" width="16" height="16" rx="4.5"/>',
    note: '<path d="M12 3v10.55A4 4 0 1 0 14 17V7h4V3z"/>',
    photo: '<path fill-rule="evenodd" d="M3 5h18v14H3zm2 2v8l4-4 3 3 2.5-2.5L19 16V7z"/>',
    play: '<path d="M7 4v16l13-8z"/>',
    pause: '<path d="M6 4h4v16H6zm8 0h4v16h-4z"/>',
    prev: '<path d="M6 5h2v14H6zm3.5 7L19 5v14z"/>',
    next: '<path d="M16 5h2v14h-2zM5 5l9.5 7L5 19z"/>',
    stop: '<rect x="6" y="6" width="12" height="12" rx="2.5"/>',
    chat: '<path d="M12 3a9 9 0 0 0-7.8 13.5L3 21l4.6-1.2A9 9 0 1 0 12 3zm-3.2 5h1.4c.3 0 .5.2.6.4l.7 1.7c.1.2 0 .5-.1.7l-.6.7a6.5 6.5 0 0 0 3.2 3l.7-.7c.2-.2.5-.2.7-.1l1.7.7c.2.1.4.3.4.6v1.3c0 .6-.5 1.1-1.1 1.1A8.7 8.7 0 0 1 7.7 9.1c0-.6.5-1.1 1.1-1.1z"/>'
};
// Paused music keeps the island showing it only this long; then it rests (hover still shows the player).
const PAUSE_KEEP_MS = 5000;
let pausedAt = 0;
// Stopped with the stop button: that track stays hidden until something plays.
let dismissed = null;

function wanted() {
    if (overlay) return overlay;
    if (hover) return media ? 'player' : 'home';
    return media && (media.Playing || Date.now() - pausedAt < PAUSE_KEEP_MS) ? 'mini' : 'idle';
}

function render() {
    const st = wanted();
    island.classList.toggle('playing', !!(media && media.Playing));
    if (st === shown) return;
    const prev = shown;
    shown = st;
    const [w, h, r] = SIZES[st];
    // Only the state classes change: overwriting className also wiped the Liquid Glass classes (lg-host...), and
    // the glass went transparent every time the island grew.
    for (const c of [...island.classList]) if (c.startsWith('st-')) island.classList.remove(c);
    island.classList.add(`st-${st}`);
    island.classList.toggle('playing', !!(media && media.Playing));
    const root = document.documentElement.style;
    root.setProperty('--w', `${w}px`);
    root.setProperty('--h', `${h}px`);
    root.setProperty('--r', `${r}px`);
    // Joined to pods, the corners on that side and their fillets follow from these at every frame (island.css).
    if (prev && (st === 'notify' || st === 'osd')) {
        frame.classList.remove('pop');
        void frame.offsetWidth;
        frame.classList.add('pop');
    }
    layout();
}

// ---------- Layout: the island in the middle, pods outward from its edges ----------
let rightEnd = 0;

function layout() {
    const [w, h] = SIZES[shown || 'idle'];
    const cx = window.innerWidth / 2;
    const targets = { island: { x: cx - w / 2 - SHOULDER, w: w + SHOULDER * 2 + 1, h: h + 1 } };
    const sh = joined ? SHOULDER : 9;              // pod shoulder (joined: only at the ends of the bar)
    const gap = joined ? -1 : sh * 2 + 6;          // joined pieces overlap a pixel, so no seam shows between them
    const first = joined ? -1 : SHOULDER + sh + 6;
    for (const side of ['left', 'right']) {
        const list = pods.filter(p => p.side === side);
        const outerSide = side === 'left' ? 'l' : 'r', innerSide = side === 'left' ? 'r' : 'l';
        let edge = w / 2 + first;                  // centre to this pod's inner edge
        if (side === 'right') rightEnd = w / 2;
        list.forEach((p, i) => {
            const outer = i === list.length - 1;
            const rest = (list.length - 1 - i) * (POD_W + gap);
            const size = p.open ? openSize(p, cx - edge - rest - 16) : { w: POD_W, h: BAR };
            const x = side === 'left' ? -edge - size.w : edge;
            const s = p.el.style;
            s.transform = `translateX(${x}px)`;
            s.width = `${size.w}px`;
            s.setProperty('--ph', `${size.h}px`);
            if (p.open) {
                p.body.style.width = `${size.w}px`;
                p.body.style.height = `${size.h}px`;
            }
            const inner = p.open ? 22 : joined ? 0 : 14, out = p.open ? 22 : joined ? (outer ? 17 : 0) : 14;
            s.setProperty('--rl', `${side === 'left' ? out : inner}px`);
            s.setProperty('--rr', `${side === 'left' ? inner : out}px`);
            s.setProperty('--sh', `${sh}px`);
            const c = p.el.classList;
            c.toggle('open', p.open);
            c.toggle('sh-' + outerSide, !joined || outer);
            c.toggle('sh-' + innerSide, !joined);
            c.toggle('fl-' + innerSide, joined);
            c.toggle('fl-' + outerSide, joined && !outer);
            const pad = joined ? SHOULDER : sh;
            targets[p.id] = { x: cx + x - pad, w: size.w + pad * 2 + 1, h: size.h + 1 };
            if (p.type === 'whatsapp') {
                const moved = p.box && p.open && (p.box.x !== cx + x || p.box.w !== size.w);
                p.box = { x: cx + x, w: size.w, h: size.h };
                // The island grew or shrank while the chats are open: they follow the pod.
                if (moved) { clearTimeout(p.showTimer); p.showTimer = setTimeout(() => showChats(p), 380); }
            }
            edge += size.w + gap;
            // Joined, the tab ends the bar: after the last pod on the right.
            if (side === 'right' && outer && joined) rightEnd = edge - gap;
        });
    }
    // The hide tab sticks to the island's right end (to the bar's, joined); centred and alone while hidden.
    const bx = islandHidden ? cx - 7 : cx + rightEnd - 1;
    hideBtn.style.transform = `translateX(${bx}px)`;
    hideBtn.classList.toggle('alone', islandHidden);
    const button = { x: bx - (islandHidden ? 6 : 0), w: 14 + 6 + (islandHidden ? 6 : 0) + 1, h: 21 };
    pushShapes(islandHidden ? { hide: button } : { ...targets, hide: button });
    // The pieces are moving to new sizes: ask for the capture there right away (and again once they settle).
    if (document.body.classList.contains('glass') && window.LiquidGlass) { const goal = Object.values(targets); reportGlass(goal); setTimeout(reportGlass, MORPH_MS + 30); }
}

function setHidden(hidden) {
    islandHidden = hidden;
    try { localStorage.setItem('island-hidden', hidden ? '1' : '0'); } catch { }
    if (hidden) {
        pods.forEach(p => setOpen(p, false));
        hover = false;
    }
    document.body.classList.toggle('hidden-island', hidden);
    hideBtn.title = hidden ? 'Mostrar la isla' : 'Ocultar la isla';
    shown = null;
    render();
}
hideBtn.addEventListener('click', () => setHidden(!islandHidden));
document.body.classList.toggle('hidden-island', islandHidden);
hideBtn.title = islandHidden ? 'Mostrar la isla' : 'Ocultar la isla';

function openSize(p, room) {
    if (p.type === 'apps') {
        const n = p.apps.length;
        if (!n) return { w: 220, h: 104 };
        const cols = Math.min(3, n), rows = Math.ceil(n / 3);
        return { w: Math.max(160, 24 + cols * 76 + (cols - 1) * 4), h: 48 + rows * 78 + (rows - 1) * 4 };
    }
    if (p.type === 'whatsapp') return { w: 400, h: 560 };
    if (p.type === 'music') return { w: 300, h: 126 + (p.songs.length ? Math.min(p.songs.length, 7) * 30 : 40) };
    // A photo opens in its own shape, as large as the screen has room for beside the island.
    if (!p.photo || !p.ratio) return { w: 220, h: p.photo ? 160 : 92 };
    const maxW = Math.max(160, Math.min(480, room)) - 16, maxH = 304;
    let iw = maxW, ih = iw / p.ratio;
    if (ih > maxH) { ih = maxH; iw = ih * p.ratio; }
    return { w: Math.round(iw) + 16, h: Math.round(ih) + 16 };
}

// The window is cut to these rectangles. While things move, each one covers where it was and where it is going
// (plus the spring's overshoot); once they settle, only where they are.
let reported = {}, lastShapes = '', settleTimer = 0;

function pushShapes(targets) {
    const key = JSON.stringify(targets);
    if (key === lastShapes) return;
    lastShapes = key;
    const moving = {};
    for (const k in targets) {
        const a = targets[k], b = reported[k] || a;
        const x = Math.min(a.x, b.x);
        moving[k] = { x, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.h, b.h) };
    }
    sendShapes(moving, 8);
    reported = moving;
    clearTimeout(settleTimer);
    settleTimer = setTimeout(() => { reported = targets; sendShapes(targets, 0); }, MORPH_MS);
}

function sendShapes(rects, pad) {
    post({
        action: 'shapes',
        shapes: Object.values(rects).map(r => ({ x: Math.floor(r.x - pad), y: 0, w: Math.ceil(r.w + pad * 2), h: Math.ceil(r.h + pad) }))
    });
}

// ---------- Hover: open the player / home view, close a moment after the pointer leaves ----------
frame.addEventListener('mouseenter', () => { clearTimeout(leaveTimer); hover = true; render(); });
frame.addEventListener('mouseleave', () => {
    clearTimeout(leaveTimer);
    leaveTimer = setTimeout(() => { hover = false; render(); }, 380);
});

// ---------- Overlays: notifications queue up; volume / charging update in place ----------
function showOverlay(kind, ms) {
    overlay = kind;
    render();
    clearTimeout(overlayTimer);
    overlayTimer = setTimeout(endOverlay, ms);
}

function endOverlay() {
    // Still reading a notification: keep it a little longer.
    if (overlay === 'notify' && frame.matches(':hover')) { overlayTimer = setTimeout(endOverlay, 1200); return; }
    overlay = null;
    if (queue.length) { showNotification(queue.shift()); return; }
    render();
}

function showNotification(n) {
    $('ntApp').textContent = n.app || 'Notificación';
    $('ntTitle').textContent = n.title || '';
    $('ntBody').textContent = n.body || '';
    $('ntIcon').style.backgroundImage = n.icon ? `url("${n.icon}")` : '';
    showOverlay('notify', 5200);
}

// Clicking a notification dismisses it (the next one in line follows).
island.querySelector('.v-notify').addEventListener('click', () => {
    clearTimeout(overlayTimer);
    overlay = null;
    if (queue.length) showNotification(queue.shift()); else render();
});

const SPEAKER = ['<path d="M3 9v6h4l5 4V5L7 9z"/>', '<path d="M3 9v6h4l5 4V5L7 9zm11.5 3a4.5 4.5 0 0 0-2.5-4v8a4.5 4.5 0 0 0 2.5-4z"/>',
    '<path d="M3 9v6h4l5 4V5L7 9zm11.5 3a4.5 4.5 0 0 0-2.5-4v8a4.5 4.5 0 0 0 2.5-4zM14 3.2v2.1a7 7 0 0 1 0 13.4v2.1a9 9 0 0 0 0-17.6z"/>',
    '<path d="M3 9v6h4l5 4V5L7 9zm13.6 3 2.7-2.7-1.4-1.4-2.7 2.7-2.7-2.7-1.4 1.4 2.7 2.7-2.7 2.7 1.4 1.4 2.7-2.7 2.7 2.7 1.4-1.4z"/>'];
const BOLT = '<path d="M13 2 4 14h6l-1 8 9-12h-6z"/>';

function showOsd(o) {
    const v = Math.max(0, Math.min(100, Math.round(o.value || 0)));
    const osd = island.querySelector('.v-osd');
    osd.classList.toggle('charge', o.kind === 'charge');
    if (o.kind === 'volume') {
        $('osdIco').innerHTML = `<svg viewBox="0 0 24 24">${o.muted ? SPEAKER[3] : SPEAKER[v === 0 ? 0 : v < 50 ? 1 : 2]}</svg>`;
        $('osdLabel').textContent = o.muted ? 'Silencio' : `${v}%`;
        $('osdFill').style.width = `${o.muted ? 0 : v}%`;
    } else {
        $('osdIco').innerHTML = `<svg viewBox="0 0 24 24">${BOLT}</svg>`;
        $('osdLabel').textContent = o.on ? `Cargando ${v}%` : `Batería ${v}%`;
        $('osdFill').style.width = `${v}%`;
    }
    // A notification on screen wins; the volume does not interrupt it.
    if (overlay === 'notify') return;
    showOverlay('osd', o.kind === 'charge' ? 2400 : 1600);
}

// ---------- Media ----------
const fmt = s => `${Math.floor((s || 0) / 60)}:${String(Math.floor((s || 0) % 60)).padStart(2, '0')}`;
let lastArt = null;

function pickAccent(img) {
    const c = document.createElement('canvas');
    c.width = c.height = 20;
    const g = c.getContext('2d');
    g.drawImage(img, 0, 0, 20, 20);
    const d = g.getImageData(0, 0, 20, 20).data;
    let best = [138, 180, 255], score = -1;
    for (let i = 0; i < d.length; i += 4) {
        const mx = Math.max(d[i], d[i + 1], d[i + 2]), mn = Math.min(d[i], d[i + 1], d[i + 2]);
        const sc = (mx - mn) * (1 - Math.abs(mx / 255 - 0.78));
        if (sc > score) { score = sc; best = [d[i], d[i + 1], d[i + 2]]; }
    }
    const lum = best[0] * 0.3 + best[1] * 0.59 + best[2] * 0.11;
    if (lum < 120) best = best.map(v => Math.min(255, v + (120 - lum)));
    return `rgb(${best.join(',')})`;
}

const mediaKey = m => `${m.Title}|${m.Artist || ''}`;

function setMedia(m) {
    m = m && m.Title ? m : null;
    if (m && dismissed) {
        // The player may still report "playing" for a moment after the stop.
        if (mediaKey(m) === dismissed.key && (!m.Playing || Date.now() - dismissed.at < 2500)) m = null;
        else if (m.Playing) dismissed = null;
    }
    media = m;
    if (media && !media.Playing) pausedAt = pausedAt || Date.now();
    else pausedAt = 0;
    if (media) {
        $('plTitle').textContent = media.Title;
        $('plArtist').textContent = media.Artist || '';
        $('plPos').textContent = fmt(media.Position);
        $('plDur').textContent = fmt(media.Duration);
        $('plFill').style.width = `${media.Duration ? Math.min(100, media.Position / media.Duration * 100) : 0}%`;
        $('plPlayIco').innerHTML = media.Playing ? ICON.pause : ICON.play;
        if (media.Art !== lastArt) {
            lastArt = media.Art;
            const url = media.Art ? `url("${media.Art}")` : '';
            $('artMini').style.backgroundImage = $('artBig').style.backgroundImage = url;
            if (media.Art) {
                const img = new Image();
                img.onload = () => document.documentElement.style.setProperty('--accent', pickAccent(img));
                img.src = media.Art;
            } else document.documentElement.style.setProperty('--accent', '#8ab4ff');
        }
    }
    render();
}

// Stop: the song ends and the island goes back to rest until something else plays.
function stopMain() {
    if (media) dismissed = { key: mediaKey(media), at: Date.now() };
    // A song from one of the island's own lists stops right here; any other player gets the stop command.
    if (now && media && media.Title === now.pod.songs[now.i].name) stopMusic();
    else post({ action: 'media', op: 'stop' });
    media = null;
    pausedAt = 0;
    hover = false;
    render();
}

island.querySelectorAll('[data-op]').forEach(b => b.addEventListener('click', () => {
    if (b.dataset.op === 'stop') return stopMain();
    post({ action: 'media', op: b.dataset.op });
    if (b.dataset.op === 'playpause' && media) { media.Playing = !media.Playing; setMedia(media); }
}));
island.querySelectorAll('[data-quick]').forEach(b => b.addEventListener('click', () => {
    post({ action: 'quick', kind: b.dataset.quick });
    hover = false;
    render();
}));

// ---------- Clock ----------
function tick() {
    const d = new Date();
    const t = d.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    $('tIdle').textContent = t;
    $('tHome').textContent = t;
    const date = d.toLocaleDateString('es-ES', { weekday: 'long', day: 'numeric', month: 'long' });
    $('dHome').textContent = date.charAt(0).toUpperCase() + date.slice(1);
}
setInterval(tick, 1000);
tick();

// ---------- Pods ----------
// Light themes get dark text; a custom colour picks by its brightness.
const LIGHT_THEMES = ['blanco', 'rosa'];

function applyTheme(theme, color) {
    const b = document.body, st = b.style;
    theme = theme || 'negro';
    b.dataset.theme = theme;
    let light = LIGHT_THEMES.includes(theme);
    if (theme === 'personalizado' && /^#[0-9a-f]{6}$/i.test(color || '')) {
        st.setProperty('--c1', color);
        st.setProperty('--c2', `color-mix(in srgb, ${color} 72%, #000)`);
        const n = parseInt(color.slice(1), 16);
        light = (n >> 16) * 0.299 + ((n >> 8) & 255) * 0.587 + (n & 255) * 0.114 > 165;
    } else {
        st.removeProperty('--c1');
        st.removeProperty('--c2');
    }
    b.classList.toggle('light', light);
    b.classList.toggle('glass', theme === 'cristal');
    syncGlass();
}

// Liquid Glass theme: only the material changes (the shape, joined or apart, and the hide tab stay as chosen).
// Every piece shows what is really behind it. Apart, the island and pods are full lenses like the Control
// Center's tiles; joined, all pieces are flat frosted glass so the bar reads as one surface without seams.
function syncGlass() {
    if (!window.LiquidGlass) return;
    const on = document.body.classList.contains('glass');
    const main = [document.getElementById('island'), ...pods.map(p => p.el.querySelector('.pod-in'))];
    const small = [...document.querySelectorAll('.shoulder, .fillet, .pod .sh, .pod .fl'), hideBtn];
    for (const el of [...main, ...small]) {
        if (!el) continue;
        LiquidGlass.detach(el);
        if (on) LiquidGlass.attach(el, { wallpaper: true, flat: joined || !main.includes(el) });
    }
}
let lastGlassRects = '';
setInterval(() => reportGlass(), 400);
function reportGlass(extra) {
    if (!window.LiquidGlass) return;
    // One capture for the whole bar (every piece reads its part of it), with room to grow before the next one.
    let rects = '[]';
    // Where the pieces are now, plus where they are going (layout's targets) while they morph.
    const list = document.body.classList.contains('glass') ? [...LiquidGlass.glassRects(), ...(Array.isArray(extra) ? extra.map(r => ({ x: r.x, y: 0, w: r.w, h: r.h })) : [])] : [];
    if (list.length) {
        const x0 = Math.min(...list.map(r => r.x)) - 40, x1 = Math.max(...list.map(r => r.x + r.w)) + 40;
        const y1 = Math.max(...list.map(r => r.y + r.h)) + 24;
        rects = JSON.stringify([{ x: Math.max(0, Math.round(x0)), y: 0, w: Math.round(x1 - Math.max(0, x0)), h: Math.max(60, Math.round(y1)) }]);
    }
    if (rects === lastGlassRects) return;
    lastGlassRects = rects;
    post({ action: 'glass_rects', rects: JSON.parse(rects) });
}

function setPods(state) {
    applyTheme(state.theme, state.color);
    const tint = Math.min(100, Math.max(0, state.glassOpacity ?? 40)) / 100;
    document.body.style.setProperty('--glass-a', String(tint));
    window.LG_TINT = state.theme === 'cristal' ? tint : 0;
    joined = !!state.joined;
    // Only a change in the pods rebuilds them (a new theme or layout keeps them, and the song playing).
    const key = JSON.stringify(state.pods || []);
    const rebuild = key !== podsKey;
    podsKey = key;
    if (rebuild) {
        const playing = now && { id: now.pod.id, url: now.pod.songs[now.i].url };
        podsEl.textContent = '';
        pods = (state.pods || []).map(d => {
            const p = { ...d, apps: d.apps || [], songs: d.songs || [] };
            podsEl.append(buildPod(p));
            return p;
        });
        // The song playing goes on if its list is still there.
        now = null;
        if (playing) {
            const p = pods.find(q => q.id === playing.id && q.type === 'music');
            const i = p ? p.songs.findIndex(s => s.url === playing.url) : -1;
            if (i >= 0) now = { pod: p, i };
            else { audio.pause(); audio.removeAttribute('src'); audio.load(); }
        }
        musicUi();
    }
    document.body.classList.toggle('joined', joined);
    document.body.classList.toggle('has-l', pods.some(p => p.side === 'left'));
    document.body.classList.toggle('has-r', pods.some(p => p.side === 'right'));
    // New pods slide out from under the island.
    if (rebuild) void podsEl.offsetWidth;
    layout();
}

function buildPod(p) {
    const root = el('div', `pod ${p.side} t-${p.type}`);
    root.innerHTML = '<i class="sh l"></i><i class="sh r"></i><i class="fl l"></i><i class="fl r"></i>';
    root.style.transform = `translateX(${-POD_W / 2}px)`;
    const inner = el('div', 'pod-in'), face = el('div', 'face'), body = el('div', 'body');
    inner.append(face, body);
    root.append(inner);
    Object.assign(p, { el: root, face, body, open: false });
    if (p.type === 'apps') buildApps(p);
    else if (p.type === 'whatsapp') buildWhatsApp(p);
    else if (p.type === 'music') buildMusic(p);
    else buildPhoto(p);
    root.addEventListener('mouseenter', () => {
        clearTimeout(p.leave);
        clearTimeout(p.enter);
        // A short wait, so sweeping the pointer along the top edge does not open everything on the way.
        if (!p.open) p.enter = setTimeout(() => setOpen(p, true), 90);
    });
    root.addEventListener('mouseleave', () => {
        clearTimeout(p.enter);
        // WhatsApp's chats sit in a window of their own over the pod, so leaving the page is not leaving the pod:
        // the host watches the pointer and closes it.
        if (p.type === 'whatsapp') return;
        clearTimeout(p.leave);
        p.leave = setTimeout(() => setOpen(p, false), 380);
    });
    face.addEventListener('click', () => {
        clearTimeout(p.enter);
        setOpen(p, true);
    });
    return root;
}

function setOpen(p, open) {
    if (p.open === open) return;
    p.open = open;
    layout();
    if (p.type === 'whatsapp') {
        clearTimeout(p.showTimer);
        if (open) p.showTimer = setTimeout(() => showChats(p), 380); // once the spring has mostly opened it
        else post({ action: 'whatsapp_hide' });
    }
    if (open && p.type === 'music' && now && now.pod === p) p.list.children[now.i]?.scrollIntoView({ block: 'center' });
}

const iconUrl = name => `https://smcache.wallpaperly/icons/${encodeURIComponent(name)}`;

function appIcon(a, cls) {
    if (a.icon) {
        const img = el('img', cls);
        img.alt = '';
        img.draggable = false;
        img.src = iconUrl(a.icon);
        return img;
    }
    const i = el('i', `gen${cls ? ' ' + cls : ''}`);
    i.innerHTML = svg(ICON.app);
    return i;
}

function buildApps(p) {
    // Closed: the drawer's first icons, like a folder.
    if (!p.apps.length) p.face.innerHTML = svg(ICON.grid, 'glyph');
    else if (p.apps.length === 1) p.face.append(appIcon(p.apps[0], 'one'));
    else {
        const g = el('div', 'mini4');
        p.apps.slice(0, 4).forEach(a => g.append(appIcon(a)));
        p.face.append(g);
    }
    p.body.append(el('div', 'pb-title', p.title || 'Apps'));
    if (!p.apps.length) {
        p.body.append(el('div', 'empty', 'Añade apps a este cajón en Velvet Desktop › Isla dinámica.'));
        return;
    }
    const grid = el('div', 'apps-grid');
    grid.style.setProperty('--cols', Math.min(3, p.apps.length));
    for (const a of p.apps) {
        const b = el('button', 'app');
        b.title = a.name || '';
        b.append(appIcon(a), el('span', null, a.name || ''));
        b.addEventListener('click', () => {
            post({ action: 'launch', pod: p.id, app: a.id });
            setOpen(p, false);
        });
        grid.append(b);
    }
    p.body.append(grid);
}

function buildWhatsApp(p) {
    if (p.icon) p.face.append(appIcon({ icon: p.icon }, 'one'));
    else p.face.innerHTML = svg(ICON.chat, 'glyph wa');
    p.badge = el('i', 'badge');
    p.face.append(p.badge);
    p.el.title = p.title || 'WhatsApp';
    // Title row over the chats: back to the list while a chat is open, and the WhatsApp app.
    const head = el('div', 'wa-head');
    p.back = el('button', 'wa-back', '‹ Chats');
    p.back.addEventListener('click', () => post({ action: 'whatsapp_back' }));
    const name = el('span', 'wa-name', p.title || 'WhatsApp');
    const app = el('button', 'wa-app', 'Abrir app');
    app.addEventListener('click', () => { post({ action: 'whatsapp_app' }); setOpen(p, false); });
    head.append(p.back, name, app);
    p.body.append(head, el('div', 'empty', 'Abriendo tus chats…'));
}

// The chats window covers the open pod's body (under its title); the pod rect lets the host keep it open while the
// pointer is over either.
function showChats(p) {
    const b = p.box;
    if (!p.open || !b) return;
    post({ action: 'whatsapp_show', x: b.x + 8, y: 36, w: b.w - 16, h: b.h - 44, pod: { x: b.x, y: 0, w: b.w, h: b.h } });
}

function setWhatsAppBadge(count) {
    for (const p of pods)
        if (p.type === 'whatsapp') {
            p.badge.textContent = count > 99 ? '99+' : String(count);
            p.badge.classList.toggle('on', count > 0);
        }
}

function buildMusic(p) {
    p.face.innerHTML = svg(ICON.note, 'glyph note') + '<div class="eq"><i></i><i></i><i></i><i></i></div>';
    const head = el('div', 'mu-head'), art = el('div', 'mu-art'), meta = el('div', 'mu-meta');
    art.innerHTML = svg(ICON.note);
    p.nowName = el('b');
    meta.append(p.nowName, el('span', null, p.title || 'Música'));
    head.append(art, meta);
    const ctl = el('div', 'mu-ctl');
    const button = (path, fn, cls) => {
        const b = el('button', cls);
        b.innerHTML = svg(path);
        b.addEventListener('click', fn);
        ctl.append(b);
        return b;
    };
    button(ICON.prev, () => step(p, -1));
    p.playBtn = button(ICON.play, () => toggle(p), 'play');
    button(ICON.next, () => step(p, 1));
    p.stopBtn = button(ICON.stop, () => { if (now && now.pod === p) stopMusic(); }, 'stop');
    p.stopBtn.title = 'Detener';
    // The bar jumps to where it is clicked.
    const seek = el('div', 'mu-seek'), track = el('div', 'track');
    p.fill = el('i');
    track.append(p.fill);
    seek.append(track);
    seek.addEventListener('click', e => {
        if (!now || now.pod !== p || !audio.duration) return;
        const r = track.getBoundingClientRect();
        audio.currentTime = audio.duration * Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
    });
    p.list = el('div', 'mu-list');
    p.songs.forEach((s, i) => {
        const row = el('button', 'song');
        row.append(el('i', null, String(i + 1)), el('span', null, s.name));
        row.addEventListener('click', () => playAt(p, i));
        p.list.append(row);
    });
    if (!p.songs.length) p.list.append(el('div', 'empty', 'No hay canciones en esta carpeta.'));
    p.body.append(head, ctl, seek, p.list);
}

function buildPhoto(p) {
    if (!p.photo) {
        p.face.innerHTML = svg(ICON.photo, 'glyph');
        p.body.append(el('div', 'empty', 'Elige una foto en Velvet Desktop › Isla dinámica.'));
        return;
    }
    const thumb = el('div', 'thumb');
    thumb.style.backgroundImage = `url("${p.photo}")`;
    p.face.append(thumb);
    const img = el('img', 'photo');
    img.alt = '';
    img.draggable = false;
    img.title = p.title || '';
    img.onload = () => {
        p.ratio = img.naturalWidth / img.naturalHeight || 1;
        if (p.open) layout();
    };
    img.src = p.photo;
    img.addEventListener('click', () => {
        post({ action: 'open_photo', pod: p.id });
        setOpen(p, false);
    });
    p.body.append(img);
}

// ---------- Music: one player for every song list ----------
const audio = new Audio();
let now = null, errors = 0;

function playAt(p, i) {
    if (!p.songs.length) return;
    i = (i + p.songs.length) % p.songs.length;
    now = { pod: p, i };
    audio.src = p.songs[i].url;
    audio.play().catch(() => { });
    try { navigator.mediaSession.metadata = new MediaMetadata({ title: p.songs[i].name, artist: p.title || 'Velvet Desktop' }); } catch { }
    musicUi();
}

function stopMusic() {
    // The island stops showing this song too (the system may keep reporting it as paused for a while).
    if (now && media && media.Title === now.pod.songs[now.i].name) dismissed = { key: mediaKey(media), at: Date.now() };
    audio.pause();
    audio.removeAttribute('src');
    audio.load();
    now = null;
    try {
        navigator.mediaSession.metadata = null;
        navigator.mediaSession.playbackState = 'none';
    } catch { }
    musicUi();
}

const step = (p, d) => now && now.pod === p ? playAt(p, now.i + d) : playAt(p, d > 0 ? 0 : -1);

function toggle(p) {
    if (!now || now.pod !== p) return playAt(p, 0);
    if (audio.paused) audio.play().catch(() => { }); else audio.pause();
}

audio.addEventListener('ended', () => now && playAt(now.pod, now.i + 1));
audio.addEventListener('playing', () => { errors = 0; musicUi(); });
audio.addEventListener('pause', musicUi);
// A file that does not play is skipped (after trying the whole list, it stops).
audio.addEventListener('error', () => {
    if (now && ++errors < now.pod.songs.length) playAt(now.pod, now.i + 1);
    else musicUi();
});
audio.addEventListener('timeupdate', () => {
    if (now && audio.duration) now.pod.fill.style.width = `${audio.currentTime / audio.duration * 100}%`;
});

function musicUi() {
    for (const p of pods) {
        if (p.type !== 'music') continue;
        const mine = !!now && now.pod === p, on = mine && !audio.paused;
        const n = p.songs.length;
        p.el.classList.toggle('playing', on);
        p.nowName.textContent = mine ? p.songs[now.i].name : n ? `${n} ${n === 1 ? 'canción' : 'canciones'}` : 'Sin canciones';
        p.playBtn.innerHTML = svg(on ? ICON.pause : ICON.play);
        p.stopBtn.disabled = !mine;
        if (!mine) p.fill.style.width = '0';
        [...p.list.children].forEach((row, i) => row.classList.toggle('on', mine && i === now.i));
    }
}

try {
    const ms = navigator.mediaSession;
    ms.setActionHandler('play', () => audio.play());
    ms.setActionHandler('pause', () => audio.pause());
    ms.setActionHandler('nexttrack', () => now && playAt(now.pod, now.i + 1));
    ms.setActionHandler('previoustrack', () => now && playAt(now.pod, now.i - 1));
    ms.setActionHandler('stop', stopMusic);
} catch { }

// ---------- Music bars ----------
// They follow the sound the PC plays (the host sends its spectrum ~30 times a second while bars are on screen);
// without it (no audio device) the CSS animation stays.
let vizData = null, vizAt = 0, vizWant = false, vizLoopOn = false;
const vizPeak = [], vizLvl = [];
function vizWatch() {
    const want = !!document.querySelector('.playing .eq');
    if (want !== vizWant) { vizWant = want; post({ action: 'audio', on: want }); }
    if (want && !vizLoopOn) { vizLoopOn = true; requestAnimationFrame(vizLoop); }
}
function vizLoop() {
    const fresh = vizWant && vizData && performance.now() - vizAt < 400;
    document.body.classList.toggle('viz', !!fresh);
    if (!vizWant) {
        vizLoopOn = false; vizData = null;
        document.querySelectorAll('.eq i').forEach(i => i.style.height = '');
        return;
    }
    requestAnimationFrame(vizLoop);
    if (!fresh) return;
    const n = 5, top = vizData.reduce((a, v) => Math.max(a, v), 0);
    for (let b = 0; b < n; b++) {
        // Log-spaced bands: bass on the left, treble on the right.
        const lo = Math.round(Math.pow(64, b / n)), hi = Math.max(lo + 1, Math.round(Math.pow(64, (b + 1) / n)));
        let v = 0;
        for (let k = lo; k < hi; k++) v = Math.max(v, vizData[k] || 0);
        // Each band has its own gain, with a floor so near-silence does not jump to full height.
        vizPeak[b] = Math.max(v, (vizPeak[b] || 0) * 0.995, top * 0.2, 1e-4);
        const t = Math.pow(Math.min(1, v / vizPeak[b]), 0.8);
        const cur = vizLvl[b] || 0;
        vizLvl[b] = cur + (t - cur) * (t > cur ? 0.6 : 0.2);
    }
    document.querySelectorAll('.playing .eq').forEach(eq => {
        const bars = eq.children;
        for (let i = 0; i < bars.length; i++)
            bars[i].style.height = `${Math.round(18 + 82 * vizLvl[Math.round(i * (n - 1) / Math.max(1, bars.length - 1))])}%`;
    });
}
setInterval(vizWatch, 300);

// ---------- Host ----------
function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;
    const s = data.state;
    if (data.action === 'audio') { vizData = s; vizAt = performance.now(); }
    else if (data.action === 'media') setMedia(s);
    else if (data.action === 'notify') overlay === 'notify' ? queue.push(s) : showNotification(s);
    else if (data.action === 'osd') showOsd(s);
    else if (data.action === 'pods') { setPods(s || {}); setWhatsAppBadge(lastBadge); syncGlass(); }
    else if (data.action === 'wallpaper') {
        if (window.LiquidGlass && s) LiquidGlass.setWallpaper(s);
        document.body.classList.toggle('glass-light', !!s && s.topLum > 0.62);
    }
    else if (data.action === 'frames') { if (window.LiquidGlass) LiquidGlass.setLiveRegions(s || []); }
    else if (data.action === 'whatsapp_state') pods.forEach(p => p.back && p.back.classList.toggle('on', !!(s && s.chat)));
    else if (data.action === 'whatsapp_collapse') pods.filter(p => p.type === 'whatsapp').forEach(p => setOpen(p, false));
    else if (data.action === 'whatsapp_badge') setWhatsAppBadge(lastBadge = (s && s.count) || 0);
}

document.addEventListener('contextmenu', e => e.preventDefault());
window.addEventListener('resize', () => { shown = null; render(); });
render();
if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
