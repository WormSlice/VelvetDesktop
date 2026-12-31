'use strict';

window.onerror = (msg, url, line, col) => {
    if (window.chrome && window.chrome.webview)
        window.chrome.webview.postMessage(JSON.stringify({ action: 'js_error', error: `${msg} at ${line}:${col}` }));
};

const ICON_BASE = 'https://smcache.wallpaperly/icons/';
const THEMES = {
    liquidglass2: 'theme-liquidglass2',
    translucentstartmenu: 'theme-translucent',
    sidebyside: 'theme-sidebyside',
    onlysearch: 'theme-onlysearch',
    column: 'theme-column',
    mosaic: 'theme-mosaic',
    launchpad: 'theme-launchpad',
    spotlight: 'theme-spotlight',
    // Velvet Desktop's launcher: the start menu layout in our own look.
    desklauncher: 'theme-liquidglass2 theme-desk'
};
const GLASSY = ['liquidglass2', 'translucentstartmenu', 'sidebyside', 'onlysearch', 'column', 'mosaic'];
const MAC_BASE = 'https://macos.wallpaperly/';
const tpl = () => (state.theme || '').toLowerCase();

const $ = id => document.getElementById(id);
const menu = $('menu');
const q = $('q');
const ctxMenu = $('ctxMenu');
const powerMenu = $('powerMenu');

let state = { apps: [], pinned: [], recent: [], user: '', theme: 'LiquidGlass2', compact: false, hideRecommended: true };
let results = [];
let selected = 0;
let ctxTarget = null;

function post(msg) {
    if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(JSON.stringify(msg));
}

function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
}

function iconFor(item) {
    if (item.ThemeIcon) {
        const img = el('img', 'ico themed');
        img.src = MAC_BASE + item.ThemeIcon;
        img.alt = '';
        img.draggable = false;
        img.onerror = () => img.replaceWith(winIcon(item));
        return img;
    }
    if (state.tahoe) return macTile(item);
    return winIcon(item);
}

// Tahoe: Windows icons without MacTahoe artwork sit on a rounded tile, like macOS app icons.
function macTile(item) {
    const t = el('div', 'ico mac-tile');
    t.append(winIcon(item));
    return t;
}

function winIcon(item) {
    if (item.Icon) {
        const img = el('img', 'ico');
        img.src = ICON_BASE + item.Icon;
        img.alt = '';
        img.draggable = false;
        img.onerror = () => img.replaceWith(letterIcon(item.Name));
        return img;
    }
    return letterIcon(item.Name);
}

function letterIcon(name) {
    return el('div', 'ico letter', (name || '?').trim().charAt(0).toUpperCase());
}

function appRow(app) {
    const b = el('button', 'row');
    b.append(iconFor(app), el('span', 'name', app.Name));
    b.onclick = () => launch(app);
    b.oncontextmenu = e => openCtx(e, app);
    return b;
}

// ---------- Rendering ----------
function applyLook() {
    const key = (state.theme || '').toLowerCase();
    const behind = document.body.classList.contains('behind'); // set by applyBehind, must survive re-renders
    document.body.className = THEMES[key] || THEMES.liquidglass2;
    document.body.classList.toggle('behind', behind);
    document.body.classList.toggle('compact', !!state.compact);
    document.body.classList.toggle('dark', !!state.dark);
    document.body.classList.toggle('tahoe', !!state.tahoe);
    // The Windows designs are built from pieces of the Control Center's Liquid Glass.
    document.body.classList.toggle('glassy', !state.tahoe && !state.desk && GLASSY.includes(key));
    // Velvet Desktop: variant = <palette>[:<accent>] (hypr.css).
    if (state.desk) {
        const [pal, acc] = (state.variant || 'negro').split(':');
        // The search (spotlight) takes the launcher's look too.
        document.body.classList.add('theme-desk', `pal-${pal}`);
        if (acc) document.body.classList.add(`acc-${acc}`);
    }
    $('recSec').classList.toggle('hidden', !!state.hideRecommended);
    q.placeholder = key === 'spotlight' ? (state.desk ? 'Buscar en Velvet Desktop' : 'Buscar en GlassOS') : key === 'launchpad' ? 'Buscar' : key === 'desklauncher' ? 'Buscar…' : 'Busca aplicaciones y documentos';
}

// ---------- Launchpad: all apps in pages of icons ----------
let lpPage = 0;

function lpPerPage() {
    const cols = Math.max(4, Math.floor((window.innerWidth - 160) / 150));
    const rows = Math.max(2, Math.floor((window.innerHeight - 220) / 150));
    return { cols, rows, per: cols * rows };
}

function renderLaunchpad(list) {
    const box = $('lpGrid');
    const dots = $('lpDots');
    box.textContent = '';
    dots.textContent = '';
    const { cols, per } = lpPerPage();
    box.style.setProperty('--cols', cols);
    const pages = Math.max(1, Math.ceil(list.length / per));
    lpPage = Math.min(lpPage, pages - 1);
    for (const app of list.slice(lpPage * per, lpPage * per + per)) {
        const b = el('button', 'lp-app');
        b.append(iconFor(app), el('span', null, app.Name));
        b.onclick = e => { e.stopPropagation(); launch(app); };
        b.oncontextmenu = e => { e.stopPropagation(); openCtx(e, app); };
        box.append(b);
    }
    for (let i = 0; i < pages; i++) {
        const d = el('button', 'lp-dot' + (i === lpPage ? ' on' : ''));
        d.onclick = e => { e.stopPropagation(); lpPage = i; renderLaunchpad(list); };
        dots.append(d);
    }
    dots.classList.toggle('hidden', pages < 2);
}

function lpList() {
    const needle = normalize(q.value.trim());
    return needle ? state.apps.filter(a => normalize(a.Name).includes(needle)) : state.apps;
}

$('launchpad').addEventListener('click', e => {
    // Clicking the empty background closes Launchpad, like on macOS.
    if (!e.target.closest('.lp-app, .lp-dot, .search')) post({ action: 'hide' });
});
$('launchpad').addEventListener('wheel', e => {
    const pages = Math.max(1, Math.ceil(lpList().length / lpPerPage().per));
    const next = Math.max(0, Math.min(pages - 1, lpPage + (e.deltaY > 0 ? 1 : -1)));
    if (next !== lpPage) { lpPage = next; renderLaunchpad(lpList()); }
}, { passive: true });
window.addEventListener('resize', () => { if (tpl() === 'launchpad') renderLaunchpad(lpList()); });

// ---------- Spotlight: the window follows the content height ----------
function reportSpotlightHeight() {
    if (tpl() !== 'spotlight') return;
    requestAnimationFrame(() => {
        // The menu fills the window, so measure the content itself: search field + results list.
        const bar = document.querySelector('.search').offsetHeight;
        const searching = document.body.classList.contains('searching');
        // The results pane stretches to the window; its list and title give the real content height.
        const head = $('results').querySelector('header');
        const list = searching ? $('resList').offsetHeight + (head ? head.offsetHeight + 16 : 0) + 22 : 0;
        post({ action: 'height', h: Math.min(bar + list + 2, 520) });
    });
}

function renderPinned() {
    const grid = $('pinned');
    grid.textContent = '';
    const isOnlySearch = (state.theme || '').toLowerCase() === 'onlysearch';
    const list = isOnlySearch ? state.pinned.slice(0, 12) : state.pinned;
    if (list.length === 0) {
        grid.append(el('div', 'empty', 'Haz clic derecho en una app para anclarla aquí.'));
        return;
    }
    for (const app of list) {
        const t = el('button', 'tile');
        t.title = app.Name;
        t.append(iconFor(app), el('span', null, app.Name));
        t.onclick = () => launch(app);
        t.oncontextmenu = e => openCtx(e, app);
        grid.append(t);
    }
}

function renderRecent() {
    const box = $('recent');
    box.textContent = '';
    if (state.recent.length === 0) {
        box.append(el('div', 'empty', 'Los archivos que abras aparecerán aquí.'));
        return;
    }
    for (const r of state.recent) {
        const b = el('button', 'rec');
        const meta = el('span', 'meta');
        meta.append(el('span', 'name', r.Name), el('span', 'when', r.When));
        b.append(iconFor(r), meta);
        b.onclick = () => { post({ action: 'open', path: r.Path }); };
        box.append(b);
    }
}

function renderAll() {
    const list = $('allList');
    list.textContent = '';
    let current = '';
    for (const app of state.apps) {
        let first = (app.Name || '#').charAt(0).toUpperCase();
        if (!/[A-ZÁÉÍÓÚÑ]/.test(first)) first = '#';
        if (first !== current) {
            current = first;
            list.append(el('div', 'letter-head', first));
        }
        list.append(appRow(app));
    }
}

function render() {
    applyLook();
    if (tpl() === 'launchpad') {
        lpPage = 0;
        renderLaunchpad(lpList());
        return;
    }
    $('userName').textContent = state.user || '';
    // The Windows account picture; its initial when the account has none.
    const avatar = $('avatar');
    avatar.classList.toggle('photo', !!state.avatar);
    avatar.style.backgroundImage = state.avatar ? `url("${state.avatar}")` : '';
    avatar.textContent = (state.user || '?').charAt(0).toUpperCase();
    renderPinned();
    renderRecent();
    renderAll();
    if (q.value) search(q.value);
}

// ---------- Search ----------
function normalize(s) {
    return (s || '').normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}

function search(text) {
    const needle = normalize(text.trim());
    document.body.classList.toggle('searching', needle.length > 0);
    if (!needle) return;

    const scored = [];
    for (const app of state.apps) {
        const name = normalize(app.Name);
        let score = -1;
        if (name.startsWith(needle)) score = 3;
        else if (name.split(/[\s\-_.]+/).some(w => w.startsWith(needle))) score = 2;
        else if (name.includes(needle)) score = 1;
        if (score >= 0) scored.push({ app, score });
    }
    scored.sort((a, b) => b.score - a.score || a.app.Name.localeCompare(b.app.Name));
    results = scored.slice(0, 40).map(s => s.app);
    selected = 0;

    const list = $('resList');
    list.textContent = '';
    $('resTitle').textContent = results.length ? 'Mejor coincidencia' : 'Sin resultados';
    results.forEach((app, i) => {
        const row = appRow(app);
        if (i === selected) row.classList.add('selected');
        list.append(row);
    });
}

function moveSelection(delta) {
    if (!results.length) return;
    selected = (selected + delta + results.length) % results.length;
    const rows = $('resList').querySelectorAll('.row');
    rows.forEach((r, i) => r.classList.toggle('selected', i === selected));
    rows[selected].scrollIntoView({ block: 'nearest' });
}

// ---------- Actions ----------
function launch(app) {
    post({ action: 'launch', id: app.Id });
}

function isPinned(app) {
    return state.pinned.some(p => p.Id === app.Id);
}

function openCtx(e, app) {
    e.preventDefault();
    ctxTarget = app;
    $('ctxPin').textContent = isPinned(app) ? 'Desanclar de Inicio' : 'Anclar a Inicio';
    ctxMenu.classList.remove('hidden');
    const w = ctxMenu.offsetWidth, h = ctxMenu.offsetHeight;
    ctxMenu.style.left = Math.min(e.clientX, window.innerWidth - w - 6) + 'px';
    ctxMenu.style.top = Math.min(e.clientY, window.innerHeight - h - 6) + 'px';
}

function closePopups() {
    ctxMenu.classList.add('hidden');
    powerMenu.classList.add('hidden');
}

function resetView() {
    q.value = '';
    document.body.classList.remove('searching', 'view-all');
    closePopups();
    $('home').scrollTop = 0;
}

$('ctxPin').onclick = () => {
    if (!ctxTarget) return;
    const pinned = isPinned(ctxTarget);
    post({ action: pinned ? 'unpin' : 'pin', id: ctxTarget.Id });
    // Update immediately; the host confirms with a fresh render.
    if (pinned) state.pinned = state.pinned.filter(p => p.Id !== ctxTarget.Id);
    else state.pinned.push(ctxTarget);
    renderPinned();
    closePopups();
};
$('ctxOpen').onclick = () => { if (ctxTarget) launch(ctxTarget); closePopups(); };

$('allBtn').onclick = () => document.body.classList.add('view-all');
$('backBtn').onclick = () => document.body.classList.remove('view-all');
$('settingsBtn').onclick = () => post({ action: 'settings' });
$('userBtn').onclick = () => post({ action: 'user' });
$('powerBtn').onclick = e => { e.stopPropagation(); powerMenu.classList.toggle('hidden'); };
powerMenu.querySelectorAll('button').forEach(b => b.onclick = () => post({ action: 'power', kind: b.dataset.power }));

document.addEventListener('mousedown', e => {
    if (!ctxMenu.contains(e.target)) ctxMenu.classList.add('hidden');
    if (!powerMenu.contains(e.target) && e.target.closest('#powerBtn') === null) powerMenu.classList.add('hidden');
});
document.addEventListener('contextmenu', e => e.preventDefault());

q.addEventListener('input', () => {
    if (tpl() === 'launchpad') {
        lpPage = 0;
        renderLaunchpad(lpList());
        return;
    }
    search(q.value);
    reportSpotlightHeight();
});

document.addEventListener('keydown', e => {
    if (e.key === 'Escape') {
        if (!ctxMenu.classList.contains('hidden') || !powerMenu.classList.contains('hidden')) closePopups();
        else if (q.value) { q.value = ''; search(''); }
        else post({ action: 'hide' });
        e.preventDefault();
        return;
    }
    if (tpl() === 'launchpad') {
        const list = lpList();
        if (e.key === 'Enter' && q.value && list[0]) { launch(list[0]); e.preventDefault(); return; }
        if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
            const pages = Math.max(1, Math.ceil(list.length / lpPerPage().per));
            lpPage = Math.max(0, Math.min(pages - 1, lpPage + (e.key === 'ArrowRight' ? 1 : -1)));
            renderLaunchpad(list);
            e.preventDefault();
            return;
        }
    }
    if (document.body.classList.contains('searching')) {
        if (e.key === 'ArrowDown') { moveSelection(1); e.preventDefault(); return; }
        if (e.key === 'ArrowUp') { moveSelection(-1); e.preventDefault(); return; }
        if (e.key === 'Enter' && results[selected]) { launch(results[selected]); e.preventDefault(); return; }
    }
    // Typing anywhere goes to the search box, like the Windows Start menu.
    if (document.activeElement !== q && e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey) q.focus();
});

// ---------- Host messages ----------
function applyBehind(b) {
    document.body.classList.toggle('behind', !!b);
    // macOS mode: Spotlight's sheet and the Launchpad search pill are Liquid Glass lenses (shared liquidglass.js).
    // The Windows designs: separate pieces (or one sheet) of the Control Center's glass over the capture.
    const search = document.querySelector('.search'), body = document.querySelector('.body'), foot = document.querySelector('footer');
    const glassy = document.body.classList.contains('glassy');
    if (window.LiquidGlass) {
        for (const el of [menu, search, body, foot]) if (el) LiquidGlass.detach(el);
        if (b && glassy) {
            LiquidGlass.setWallpaper({ url: b.url, x: 0, y: 0, w: b.w, h: b.h });
            const pieces = tpl() === 'translucentstartmenu' ? [menu] : tpl() === 'onlysearch' ? [search, body] : [search, body, foot];
            for (const el of pieces) LiquidGlass.attach(el, { wallpaper: true });
        } else if (b && !document.body.classList.contains('theme-desk')) {
            for (const el of [menu, search]) LiquidGlass.attach(el, { lensOnly: true });
        }
    }
    if (!b) return null;
    document.body.style.setProperty('--behind', `url("${b.url}")`);
    document.body.style.setProperty('--bw', `${b.w}px`);
    document.body.style.setProperty('--bh', `${b.h}px`);
    const img = new Image();
    img.src = b.url;
    return img.decode().catch(() => { });
}

function onHostMessage(e) {
    let data = e.data;
    if (typeof data === 'string') { try { data = JSON.parse(data); } catch { return; } }
    if (!data) return;

    if (data.action === 'render') {
        state = Object.assign(state, data.state);
        render();
    } else if (data.action === 'show') {
        // macOS mode: the host keeps the window hidden until the captured background is ready.
        if (window.LiquidGlass) LiquidGlass.liveBackdrop(false); // no frame left over from the last time
        state = Object.assign(state, data.state);
        applyLook(); // the theme class first: the glass depends on it
        const loaded = applyBehind(data.behind);
        if (loaded) loaded.then(() => post({ action: 'presented' }));
        resetView();
        render();
        menu.classList.remove('open');
        void menu.offsetWidth;
        menu.classList.add('open');
        setTimeout(() => q.focus(), 30);
        reportSpotlightHeight();
    } else if (data.action === 'frame') {
        if (window.LiquidGlass) LiquidGlass.setLiveFrame(data.src);
    } else if (data.action === 'visible') {
        // Live background behind the glass, except Launchpad (full screen and heavily blurred: a still is enough).
        if (window.LiquidGlass && !document.body.classList.contains('theme-launchpad')) {
            LiquidGlass.liveBackdrop(true);
            post({ action: 'live', on: true });
        }
        menu.classList.remove('open');
        void menu.offsetWidth;
        menu.classList.add('open');
        setTimeout(() => q.focus(), 30);
    } else if (data.action === 'hidden') {
        menu.classList.remove('open');
        resetView();
    }
}

if (window.chrome && window.chrome.webview) {
    window.chrome.webview.addEventListener('message', onHostMessage);
    post({ action: 'ready' });
}
