'use strict';

window.onerror = (msg, url, line, col) => post({ action: 'js_error', error: `${msg} at ${line}:${col}` });

const ICONS = 'https://macos.wallpaperly/icons/status/';
const $ = id => document.getElementById(id);
const menu = $('menu');
const cc = $('cc');

let ctx = { appName: 'Escritorio', batteryInfo: '', dark: false };

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

function setSym(el, name) { el.style.setProperty('--img', `url("${ICONS}${name}.svg")`); }
document.querySelectorAll('.sym[data-icon]').forEach(el => setSym(el, el.dataset.icon));

// ---------- Menus ("keys" go to the app that was in front when the menu opened) ----------
const K = (label, keys, kbd) => ({ label, kbd, act: { action: 'keys', keys } });
const A = (label, action, extra, kbd) => ({ label, kbd, act: Object.assign({ action }, extra || {}) });
const SEP = { sep: true };

const MENUS = {
    system: () => [
        A('Acerca de este equipo', 'open', { target: 'ms-settings:about' }),
        SEP,
        A('Configuración del Sistema…', 'open', { target: 'ms-settings:' }),
        A('Microsoft Store…', 'open', { target: 'ms-windows-store:' }),
        SEP,
        A('Forzar salida…', 'open', { target: 'taskmgr.exe' }, '⌥⌘⎋'),
        SEP,
        A('Reposo', 'power', { kind: 'sleep' }),
        A('Reiniciar…', 'power', { kind: 'restart' }),
        A('Apagar…', 'power', { kind: 'shutdown' }),
        SEP,
        A('Bloquear pantalla', 'power', { kind: 'lock' }, '⌃⌘Q'),
        A('Cerrar sesión…', 'power', { kind: 'signout' })
    ],
    app: () => [
        A(`Acerca de ${ctx.appName}`, 'keys', { keys: ['f1'] }),
        SEP,
        A(`Ocultar ${ctx.appName}`, 'window', { op: 'minimize' }, '⌘H'),
        SEP,
        A(`Salir de ${ctx.appName}`, 'window', { op: 'close' }, '⌘Q')
    ],
    file: () => [
        K('Nueva ventana', ['ctrl', 'n'], '⌘N'),
        K('Nueva pestaña', ['ctrl', 't'], '⌘T'),
        K('Abrir…', ['ctrl', 'o'], '⌘O'),
        SEP,
        K('Cerrar pestaña', ['ctrl', 'w'], '⌘W'),
        K('Guardar', ['ctrl', 's'], '⌘S'),
        K('Guardar como…', ['ctrl', 'shift', 's'], '⇧⌘S'),
        SEP,
        K('Imprimir…', ['ctrl', 'p'], '⌘P')
    ],
    edit: () => [
        K('Deshacer', ['ctrl', 'z'], '⌘Z'),
        K('Rehacer', ['ctrl', 'y'], '⇧⌘Z'),
        SEP,
        K('Cortar', ['ctrl', 'x'], '⌘X'),
        K('Copiar', ['ctrl', 'c'], '⌘C'),
        K('Pegar', ['ctrl', 'v'], '⌘V'),
        K('Seleccionar todo', ['ctrl', 'a'], '⌘A'),
        SEP,
        K('Buscar…', ['ctrl', 'f'], '⌘F'),
        SEP,
        K('Emoji y símbolos', ['win', 'period'], '⌃⌘Espacio')
    ],
    view: () => [
        K('Acercar', ['ctrl', 'plus'], '⌘+'),
        K('Alejar', ['ctrl', 'minus'], '⌘−'),
        K('Tamaño real', ['ctrl', '0'], '⌘0'),
        SEP,
        K('Actualizar', ['f5'], '⌘R'),
        K('Pantalla completa', ['f11'], '⌃⌘F')
    ],
    window: () => [
        A('Minimizar', 'window', { op: 'minimize' }, '⌘M'),
        A('Zoom', 'window', { op: 'zoom' }),
        SEP,
        K('Mosaico a la izquierda', ['win', 'left']),
        K('Mosaico a la derecha', ['win', 'right']),
        SEP,
        K('Mission Control', ['win', 'tab'], '⌃↑'),
        K('Mostrar escritorio', ['win', 'd'], 'F11')
    ],
    help: () => [
        A(`Ayuda de ${ctx.appName}`, 'keys', { keys: ['f1'] }),
        A('Consejos de Windows', 'open', { target: 'ms-get-started:' })
    ],
    battery: () => [
        { info: ctx.batteryInfo || 'Sin batería' },
        SEP,
        A('Opciones de batería…', 'open', { target: 'ms-settings:batterysaver' })
    ],
    notifications: () => [
        A('Notificaciones', 'keys', { keys: ['win', 'n'] }),
        A('Ajustes de fecha y hora…', 'open', { target: 'ms-settings:dateandtime' })
    ]
};

function buildMenu(name) {
    menu.textContent = '';
    for (const item of (MENUS[name] || MENUS.system)()) {
        if (item.sep) {
            menu.append(Object.assign(document.createElement('div'), { className: 'sep' }));
        } else if (item.info) {
            menu.append(Object.assign(document.createElement('div'), { className: 'info', textContent: item.info }));
        } else {
            const b = document.createElement('button');
            b.className = 'mi';
            b.append(Object.assign(document.createElement('span'), { textContent: item.label }));
            if (item.kbd) b.append(Object.assign(document.createElement('kbd'), { textContent: item.kbd }));
            b.onclick = () => post({ action: 'menuAction', act: item.act });
            menu.append(b);
        }
    }
}

// The window is sized by the host; tell it how tall the content is.
function reportHeight() {
    // Measure the visible content, not the glass sheet (it stretches to the window).
    const content = cc.classList.contains('hidden') ? menu : cc;
    post({ action: 'height', h: Math.ceil(content.offsetHeight) });
}

// ---------- Control Center ----------
const ccPost = (op, value) => post({ action: 'cc', op, value });
const ccOpen = target => post({ action: 'menuAction', act: { action: 'open', target } });
const ccKeys = keys => post({ action: 'menuAction', act: { action: 'keys', keys } });
$('ccWifi').onclick = () => ccPost('wifi');
$('ccBt').onclick = () => ccPost('bluetooth');
$('ccDark').onclick = () => ccPost('dark');
$('ccShare').onclick = () => ccOpen('ms-settings:crossdevice');
$('ccFocus').onclick = () => ccOpen('ms-settings:quiethours');
$('ccTasks').onclick = () => ccKeys(['win', 'tab']);
$('ccMirror').onclick = () => ccKeys(['win', 'p']);
$('ccCalc').onclick = () => ccOpen('calculator:');
$('ccTimer').onclick = () => ccOpen('ms-clock:');
$('ccShot').onclick = () => ccOpen('ms-screenclip:');
$('ccOut').onclick = () => ccOpen('ms-settings:sound');
$('ccSettings').onclick = () => ccOpen('ms-settings:');
$('ccGear').onclick = () => ccOpen('ms-settings:');
$('ccNotif').onclick = () => ccKeys(['win', 'n']);
$('ccPrev').onclick = () => ccPost('prev');
$('ccPlay').onclick = () => ccPost('playpause');
$('ccNext').onclick = () => ccPost('next');

// Sliders: pointer drag on a plain track (value 0-100 in data-value).
function setTrack(el, v) {
    el.dataset.value = v;
    el.querySelector('.fill').style.width = `${v}%`;
    el.setAttribute('aria-valuenow', v);
}
const timers = {};
for (const el of document.querySelectorAll('.track')) {
    const op = el.dataset.op;
    const update = e => {
        const r = el.getBoundingClientRect();
        const value = Math.round(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * 100);
        setTrack(el, value);
        if (op === 'volume') setSym($('ccVolIco'), volIcon(value, false));
        clearTimeout(timers[op]);
        timers[op] = setTimeout(() => ccPost(op, value), 30);
    };
    el.addEventListener('pointerdown', e => { el.setPointerCapture(e.pointerId); update(e); });
    el.addEventListener('pointermove', e => { if (el.hasPointerCapture(e.pointerId)) update(e); });
}

function volIcon(v, muted) {
    if (muted || v === 0) return 'audio-volume-muted-symbolic';
    return v < 34 ? 'audio-volume-low-symbolic' : v < 67 ? 'audio-volume-medium-symbolic' : 'audio-volume-high-symbolic';
}

function renderCc(s) {
    if (!s) return;
    $('ccWifiName').textContent = s.WifiName || (s.WifiOn ? 'Activado' : 'Desactivado');
    $('ccWifi').querySelector('.ico').classList.toggle('on', !!(s.WifiOn || s.WifiName));
    $('ccBt').querySelector('.ico').classList.toggle('on', !!s.BtOn);
    $('ccBtState').textContent = s.BtOn === null ? 'No disponible' : (s.BtOn ? 'Activado' : 'Desactivado');
    $('ccDark').classList.toggle('on', !!ctx.dark);
    const noBright = s.Brightness === null || s.Brightness === undefined;
    $('ccBright').classList.toggle('disabled', noBright);
    if (!noBright) setTrack($('ccBright'), s.Brightness);
    if (s.Volume !== null && s.Volume !== undefined) {
        setTrack($('ccVol'), s.Volume);
        setSym($('ccVolIco'), volIcon(s.Volume, s.Muted));
    }
    $('ccTitle').textContent = s.Title || 'No se está reproduciendo nada';
    $('ccArtist').textContent = s.Artist || '';
    $('ccArt').style.backgroundImage = s.Art ? `url("${s.Art}")` : '';
    $('ccPlayIco').innerHTML = s.Playing ? '<path d="M4 2.5h3v11H4zM9 2.5h3v11H9z"/>' : '<path d="M4 2.5v11l9-5.5z"/>';
}

// ---------- Liquid glass: the shared lens (../liquidglass.js), one per tile size ----------
// Menus: the sheet itself is the lens (it follows the menu's height).
LiquidGlass.attach($('glass'), { lensOnly: true });

// Control Center: the window is transparent between the tiles (the live desktop shows there); under each tile
// goes its slice of the capture, which the tile's lens refracts and frosts.
function applyLiquidGlass() {
    const desk = document.body.classList.contains('desk'); // Velvet Desktop: solid tiles, no glass
    for (const el of cc.querySelectorAll('.tile'))
        desk ? LiquidGlass.detach(el) : LiquidGlass.attach(el, { wallpaper: true });
    LiquidGlass.refresh();
}

// ---------- Bloom-in: tiles spring out of the Control Center button, sharpening as they land ----------
let bloomFrame = 0;

// Damped spring, slightly underdamped so the tiles settle with a soft overshoot.
function spring(t) {
    const w0 = 21, zeta = 0.7, wd = w0 * Math.sqrt(1 - zeta * zeta);
    return 1 - Math.exp(-zeta * w0 * t) * (Math.cos(wd * t) + (zeta * w0 / wd) * Math.sin(wd * t));
}

function bloomIn() {
    cancelAnimationFrame(bloomFrame);
    cc.classList.remove('pre');
    applyLiquidGlass();
    cc.classList.remove('blooming');
    void cc.offsetWidth;
    cc.classList.add('blooming');
    const tiles = [...cc.querySelectorAll('.tile')];
    const clear = () => tiles.forEach(el => { el.style.transform = el.style.opacity = el.style.filter = ''; });
    clear();
    const layout = tiles.map(el => {
        const r = el.getBoundingClientRect();
        return { cx: r.left + r.width / 2, cy: r.top + r.height / 2 };
    });
    // The button sits in the menu bar just above the panel's right part.
    const ox = window.innerWidth - 104, oy = -14;
    const delays = layout.map(b => Math.hypot(b.cx - ox, b.cy - oy) / 520 * 0.09);
    const last = Math.max(...delays) + 0.55;
    const start = performance.now();

    const step = now => {
        const t = (now - start) / 1000;
        if (t >= last) { clear(); LiquidGlass.refresh(); return; }
        tiles.forEach((el, i) => {
            const lt = t - delays[i];
            const p = lt <= 0 ? 0 : spring(lt);
            const travel = 0.25 + 0.75 * p;
            const k = Math.max(0.05, 0.45 + 0.55 * p);
            const dx = (ox - layout[i].cx) * (1 - travel), dy = (oy - layout[i].cy) * (1 - travel);
            el.style.transform = `translate(${dx}px, ${dy}px) scale(${k})`;
            el.style.opacity = Math.min(1, p * 1.8);
            el.style.filter = `blur(${Math.max(0, (1 - p) * 10).toFixed(1)}px)`;
        });
        bloomFrame = requestAnimationFrame(step);
    };
    bloomFrame = requestAnimationFrame(step);
}

// Clicking the bare desktop around the glass closes the panel, like clicking outside it.
document.addEventListener('pointerdown', e => {
    if (e.target === document.body || e.target === $('glass') || e.target === cc || e.target.classList.contains('cc-grid'))
        post({ action: 'hide' });
});

// Returns once the capture is decoded, so the window never appears before its background.
function applyBehind(b) {
    document.body.classList.toggle('behind', !!b);
    document.body.classList.toggle('on-light', !!(b && b.light));
    if (!b) return Promise.resolve();
    document.body.style.setProperty('--behind', `url("${b.url}")`);
    document.body.style.setProperty('--bw', `${b.w}px`);
    document.body.style.setProperty('--bh', `${b.h}px`);
    LiquidGlass.setWallpaper({ url: b.url, x: 0, y: 0, w: b.w, h: b.h });
    const img = new Image();
    img.src = b.url;
    return img.decode().catch(() => { });
}

document.addEventListener('keydown', e => { if (e.key === 'Escape') post({ action: 'hide' }); });
document.addEventListener('contextmenu', e => e.preventDefault());

// ---------- Host ----------
function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;
    const s = data.state || {};
    if (data.action === 'show') {
        LiquidGlass.liveBackdrop(false); // no frame left over from the last time it was open
        const loaded = applyBehind(data.behind);
        ctx = Object.assign(ctx, s);
        document.body.classList.toggle('dark', !!s.dark);
        // Velvet Desktop: desk = <palette>[:<accent>] (hypr.css); the sheet is solid, not glass.
        document.body.className = document.body.className.replace(/\b(desk|pal-\S+|acc-\S+)\b/g, '').trim();
        if (s.desk) {
            const [pal, acc] = s.desk.split(':');
            document.body.classList.add('desk', `pal-${pal}`);
            if (acc) document.body.classList.add(`acc-${acc}`);
        }
        s.desk ? LiquidGlass.detach($('glass')) : LiquidGlass.attach($('glass'), { lensOnly: true });
        document.body.classList.toggle('cc-mode', s.kind === 'cc');
        menu.classList.toggle('hidden', s.kind !== 'menu');
        cc.classList.toggle('hidden', s.kind !== 'cc');
        cancelAnimationFrame(bloomFrame);
        if (s.kind === 'menu') buildMenu(s.menu);
        else {
            renderCc(s.cc);
            cc.classList.add('pre'); // tiles stay hidden until the window is on screen and the bloom starts
            applyLiquidGlass();
        }
        reportHeight();
        loaded.then(() => post({ action: 'presented' }));
    } else if (data.action === 'frame') {
        LiquidGlass.setLiveFrame(data.src);
    } else if (data.action === 'visible') {
        // Live background: the Control Center draws it under each tile; menus use it as the page backdrop.
        LiquidGlass.liveBackdrop(cc.classList.contains('hidden'));
        post({ action: 'live', on: true });
        if (!cc.classList.contains('hidden')) bloomIn();
        else {
            $('glass').style.animation = 'none';
            void $('glass').offsetWidth;
            $('glass').style.animation = '';
        }
    } else if (data.action === 'render') {
        renderCc(s.cc);
    }
}

if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
