// ---------- Velvet pack: 100 everyday widgets (tasks, shortcuts, system, weather, clocks, music, health, money, tools) ----------
// Each one is def(key, width, build, update, options): build makes the markup once, update refreshes it every second
// (from app.js's update loop), act holds what its [data-pk] buttons do, fast runs every frame while it is on screen.
// What the user types or ticks is kept per widget in localStorage. Ids: wallpaperly.widget.x-<key>.
(() => {
'use strict';
const PK = {};
const tr = (w, es, en) => (isEn(w) ? en : es);
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const pad = n => String(n).padStart(2, '0');
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const dayKey = (d = new Date()) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const load = (w, k, d) => { try { const v = localStorage.getItem(`pk:${w.Id}:${k}`); return v == null ? d : JSON.parse(v); } catch { return d; } };
const save = (w, k, v) => { try { localStorage.setItem(`pk:${w.Id}:${k}`, JSON.stringify(v)); } catch { } };
const post = m => window.chrome?.webview?.postMessage(JSON.stringify(m));
const open = target => post({ action: 'launch_app', app: target });
const gl = code => `<span class="pk-gl">&#x${code};</span>`;
const head = (title, right = '') => `<div class="pk-head"><span class="pk-title">${title}</span><span class="pk-right">${right}</span></div>`;
const lang = w => (isEn(w) ? 'en-US' : 'es-ES');
const hm = (w, d) => hhmm(w, d);
const dur = (w, secs) => {
    secs = Math.max(0, Math.round(secs));
    const d = Math.floor(secs / 86400), h = Math.floor(secs / 3600) % 24, m = Math.floor(secs / 60) % 60;
    return d ? `${d} ${tr(w, 'd', 'd')} ${h} h` : h ? `${h} h ${m} min` : `${m} min`;
};
const mmss = s => { s = Math.max(0, Math.ceil(s)); return s >= 3600 ? `${Math.floor(s / 3600)}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}` : `${pad(Math.floor(s / 60))}:${pad(s % 60)}`; };
const money = (v, cur) => { try { return new Intl.NumberFormat('es-CO', { style: 'currency', currency: cur || 'USD', maximumFractionDigits: v >= 1000 ? 0 : 2 }).format(v); } catch { return `${Math.round(v)} ${cur}`; } };
const num = (v, d = 0) => Number(v).toLocaleString('es-ES', { maximumFractionDigits: d, minimumFractionDigits: d });
const bytesRate = b => b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB/s` : b >= 1024 ? `${Math.round(b / 1024)} KB/s` : `${b} B/s`;
const sys = () => liveData.sys;
const info = () => liveData.info;
const media = () => liveData.media;

// A short beep (timers, alarms, metronome), made on the fly: no sound files.
let actx = null;
const audio = () => (actx ??= new (window.AudioContext || window.webkitAudioContext)());
function beep(freq = 880, len = 0.14, times = 1, gap = 0.22, vol = 0.25) {
    try {
        const a = audio(), t0 = a.currentTime + 0.02;
        for (let i = 0; i < times; i++) {
            const o = a.createOscillator(), g = a.createGain();
            o.frequency.value = freq; o.type = 'sine';
            g.gain.setValueAtTime(0, t0 + i * gap);
            g.gain.linearRampToValueAtTime(vol, t0 + i * gap + 0.01);
            g.gain.exponentialRampToValueAtTime(0.0001, t0 + i * gap + len);
            o.connect(g).connect(a.destination);
            o.start(t0 + i * gap); o.stop(t0 + i * gap + len + 0.05);
        }
    } catch { }
}
// The widget flashes to call attention (timer done, alarm, reminder).
const line = d => `<svg class="pk-ic" viewBox="0 0 24 24"><path d="${d}"/></svg>`;
const ICONS = {
    rain: line('M7 15a4 4 0 0 1-.6-7.96A6 6 0 0 1 18 8a3.5 3.5 0 0 1 0 7M8 18l-1 2.5M12 18l-1 2.5M16 18l-1 2.5'),
    white: line('M3 12h2M7 8v8M11 5v14M15 8v8M19 10v4M21 12h0'),
    brown: line('M3 12c3 0 3-5 6-5s3 10 6 10 3-5 6-5'),
    waves: line('M2 9c2.5 0 2.5-2 5-2s2.5 2 5 2 2.5-2 5-2 2.5 2 5 2M2 15c2.5 0 2.5-2 5-2s2.5 2 5 2 2.5-2 5-2 2.5 2 5 2'),
    wind: line('M3 8h11a3 3 0 1 0-3-3M3 12h16a3 3 0 1 1-3 3M3 16h8'),
    fire: line('M12 3c1 4 5 5.5 5 10a5 5 0 0 1-10 0c0-2.5 1.5-4 2.5-5 .3 2 1.2 3 2.5 3-1-3 0-6 0-8z'),
    umbrella: line('M3 12a9 9 0 0 1 18 0zM12 12v6.5a2 2 0 0 1-4 0'),
};
const flash = card => { card.classList.remove('pk-flash'); void card.offsetWidth; card.classList.add('pk-flash'); };

// Sparkline on a canvas from a list of values (0..max).
function spark(canvas, values, max, color, fill = true) {
    if (!canvas) return;
    const g = canvas.getContext('2d'), W = canvas.width, H = canvas.height;
    g.clearRect(0, 0, W, H);
    if (values.length < 2) return;
    const step = W / (values.length - 1), y = v => H - 2 - clamp(v / (max || 1), 0, 1) * (H - 4);
    g.beginPath();
    values.forEach((v, i) => (i ? g.lineTo(i * step, y(v)) : g.moveTo(0, y(v))));
    g.strokeStyle = color || getComputedStyle(canvas).color; g.lineWidth = 2; g.lineJoin = 'round'; g.stroke();
    if (fill) {
        g.lineTo(W, H); g.lineTo(0, H); g.closePath();
        const grad = g.createLinearGradient(0, 0, 0, H);
        grad.addColorStop(0, (color || getComputedStyle(canvas).color).replace('rgb(', 'rgba(').replace(')', ',0.35)'));
        grad.addColorStop(1, 'rgba(0,0,0,0)');
        g.fillStyle = grad; g.fill();
    }
}
// A ring (SVG) and its value 0..1.
const ring = (r = 42, cls = '') => `<svg class="pk-ring ${cls}" viewBox="0 0 ${2 * r + 12} ${2 * r + 12}"><circle class="pk-ring-t" cx="${r + 6}" cy="${r + 6}" r="${r}"/><circle class="pk-ring-v" cx="${r + 6}" cy="${r + 6}" r="${r}" transform="rotate(-90 ${r + 6} ${r + 6})"/></svg>`;
function setRing(svg, v) {
    const c = svg && svg.querySelector('.pk-ring-v');
    if (!c) return;
    const len = 2 * Math.PI * Number(c.getAttribute('r'));
    c.style.strokeDasharray = `${(clamp(v, 0, 1) * len).toFixed(1)} ${len.toFixed(1)}`;
}
// History of a live value (CPU, RAM, network...) shared by the widgets that draw it; one sample per second.
const hist = {};
function sample(name, v, n = 60) { const a = (hist[name] ??= []); a.push(v); if (a.length > n) a.shift(); return a; }
let sampledAt = 0;
function sampleSystem() {
    const s = sys(), now = Date.now();
    if (!s || now - sampledAt < 900) return;
    sampledAt = now;
    sample('cpu', s.Cpu, 300); sample('ram', s.Ram, 300);
    sample('down', s.NetDown || 0, 60); sample('up', s.NetUp || 0, 60);
}

function def(key, width, build, update, opt = {}) {
    PK[key] = { build, update, ...opt };
    EXTRA_WIDGETS.push({
        key: 'x-' + key, cls: 'widget-x-' + key, live: !!opt.live,
        build: w => `<div class="pk pk-${key}" data-pk-key="${key}"${opt.fast ? ' data-fast="1"' : ''} style="width:${width}px">${build(w)}</div>`
    });
}
const widgetOf = card => card.closest('.widget');
const dataOf = card => widgetOf(card)?.widgetData || {};
function refresh(card) { const k = card.dataset.pkKey; PK[k]?.update?.(card, dataOf(card), new Date()); }

// Every second: the update of each pack widget on the desktop.
widgetUpdaters.push((el, w, now) => {
    const card = el.querySelector('.pk');
    if (!card) return;
    sampleSystem();
    try { PK[card.dataset.pkKey]?.update?.(card, w, now); } catch (e) { console.error(e); }
    if (card.dataset.fast && !fastOn) { fastOn = true; requestAnimationFrame(fastLoop); }
});
// Every frame, only while a widget that needs it (stopwatch, visualizers, breathing...) is on the desktop.
let fastOn = false;
function fastLoop(t) {
    const cards = document.querySelectorAll('.pk[data-fast]');
    if (!cards.length) { fastOn = false; audioFeed(false); return; }
    cards.forEach(c => { try { PK[c.dataset.pkKey].fast(c, dataOf(c), t); } catch { } });
    if (feedAt && !document.querySelector('.pk-radialviz, .pk-waveform')) audioFeed(false);
    requestAnimationFrame(fastLoop);
}
// The spectrum from the host (the same feed as the top visualizer); kept on while a pack visualizer is shown.
let feedAt = 0;
function audioFeed(on) {
    if (on && Date.now() - feedAt > 2000) { feedAt = Date.now(); post({ action: 'audio', on: true }); }
    if (!on && feedAt && !document.querySelector('.widget-topviz')) { feedAt = 0; post({ action: 'audio', on: false }); }
}

// Buttons: [data-pk="name"] runs act[name](card, w, button). Text boxes: Enter runs [data-pk-enter], typing [data-pk-input].
document.addEventListener('click', e => {
    const b = e.target.closest('[data-pk]');
    const card = b && b.closest('.pk');
    if (!card) return;
    const fn = PK[card.dataset.pkKey]?.act?.[b.dataset.pk];
    if (!fn) return;
    e.stopPropagation();
    fn(card, dataOf(card), b);
    refresh(card);
});
document.addEventListener('keydown', e => {
    const t = e.target;
    if (!t.closest || !t.closest('.pk')) return;
    if (e.key === 'Escape') { t.blur(); return; }
    if (e.key === 'Enter' && t.dataset.pkEnter && !(t.tagName === 'TEXTAREA' && e.shiftKey)) {
        e.preventDefault();
        const card = t.closest('.pk');
        PK[card.dataset.pkKey]?.act?.[t.dataset.pkEnter]?.(card, dataOf(card), t);
        refresh(card);
    }
});
document.addEventListener('input', e => {
    const t = e.target, card = t.closest && t.closest('.pk');
    if (!card || !t.dataset.pkInput) return;
    PK[card.dataset.pkKey]?.act?.[t.dataset.pkInput]?.(card, dataOf(card), t);
});
document.addEventListener('change', e => {
    const t = e.target, card = t.closest && t.closest('.pk');
    if (!card || !t.dataset.pkChange) return;
    PK[card.dataset.pkKey]?.act?.[t.dataset.pkChange]?.(card, dataOf(card), t);
    refresh(card);
});
// Typing: the desktop overlay takes the keyboard only while a widget's text box is in use. The press itself turns it on,
// since the overlay is not the active window yet and the page gets no focus events until it is.
let typing = false;
const isField = t => !!(t && t.matches && t.matches('.widget input:not([type=range]), .widget textarea'));
const setTyping = on => { if (on !== typing) { typing = on; post({ action: 'keyboard', on }); } };
document.addEventListener('pointerdown', e => { if (isField(e.target)) setTyping(true); }, true);
document.addEventListener('focusin', e => { if (isField(e.target)) setTyping(true); });
document.addEventListener('focusout', () => setTimeout(() => { if (!isField(document.activeElement)) setTyping(false); }, 150));
// Lists are not redrawn while one of their own text boxes is being typed in.
const typingIn = card => { const a = document.activeElement; return !!(a && card.contains(a) && a.matches('input, textarea')); };
// Copy: the async clipboard needs a focused page, which the desktop overlay usually is not.
function copyText(text) {
    return (navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject()).catch(() => {
        const t = document.createElement('textarea');
        t.value = text; t.style.cssText = 'position:fixed;opacity:0';
        document.body.appendChild(t); t.select();
        const ok = document.execCommand('copy'); t.remove();
        if (!ok) throw new Error('copy');
    });
}

// What the user edits (tasks, routines...): example content the first time, so the widget explains itself. It is
// stored on first show, so ticking or editing an example keeps the rest.
function list(w, k, seed) { const v = load(w, k, null); if (v != null) return v; save(w, k, seed); return seed; }

// ================= Productivity =================

// Tasks: add with Enter, tick, remove; the done ones can be cleared at once.
def('todo', 300, w => `${head(tr(w, 'Tareas', 'Tasks'), '<b class="pk-count"></b>')}
    <div class="pk-list pk-todo-list"></div>
    <input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Nueva tarea y Enter…', 'New task, then Enter…')}">
    <button class="pk-link" data-pk="clear">${tr(w, 'Borrar las hechas', 'Clear done')}</button>`,
(card, w) => {
    const items = list(w, 'items', [{ t: tr(w, 'Revisar el correo', 'Check email'), d: true }, { t: tr(w, 'Terminar el informe', 'Finish the report'), d: false }, { t: tr(w, 'Llamar al médico', 'Call the doctor'), d: false }]);
    const key = JSON.stringify(items);
    card.querySelector('.pk-count').textContent = `${items.filter(i => i.d).length}/${items.length}`;
    const box = card.querySelector('.pk-todo-list');
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = items.length ? items.map((i, n) => `<div class="pk-row${i.d ? ' done' : ''}"><button class="pk-check" data-pk="toggle" data-i="${n}"></button><span class="pk-grow">${esc(i.t)}</span><button class="pk-x" data-pk="del" data-i="${n}">${gl('E711')}</button></div>`).join('')
        : `<div class="pk-empty">${tr(w, 'Nada pendiente. Escribe abajo.', 'All clear. Type below.')}</div>`;
}, {
    act: {
        add: (card, w, input) => { const t = input.value.trim(); if (!t) return; const items = list(w, 'items', []); items.push({ t, d: false }); save(w, 'items', items); input.value = ''; },
        toggle: (card, w, b) => { const items = list(w, 'items', []); const i = items[+b.dataset.i]; if (i) i.d = !i.d; save(w, 'items', items); },
        del: (card, w, b) => { const items = list(w, 'items', []); items.splice(+b.dataset.i, 1); save(w, 'items', items); },
        clear: (card, w) => save(w, 'items', list(w, 'items', []).filter(i => !i.d)),
    }
});

// Sticky note: a paper note you write on; four paper colours.
def('stickynote', 250, w => `<div class="pk-note-bar"><span>${tr(w, 'Nota', 'Note')}</span><span class="pk-dots">${['yellow', 'pink', 'green', 'blue'].map(c => `<button class="pk-dot ${c}" data-pk="color" data-c="${c}"></button>`).join('')}</span></div>
    <textarea class="pk-note" data-pk-input="text" placeholder="${tr(w, 'Escribe aquí…', 'Write here…')}"></textarea>`,
(card, w) => {
    card.dataset.paper = load(w, 'color', 'yellow');
    const ta = card.querySelector('.pk-note');
    if (document.activeElement !== ta) ta.value = load(w, 'text', tr(w, 'Comprar pan\nPagar el internet antes del 15\nIdea: fondo de pantalla para el cuarto', 'Buy bread\nPay the internet bill\nIdea: new wallpaper'));
}, { act: { text: (card, w, t) => save(w, 'text', t.value), color: (card, w, b) => save(w, 'color', b.dataset.c) } });

// Habits: three habits through this week, the streak of each; the names are edited in place.
const WEEK_ES = ['L', 'M', 'X', 'J', 'V', 'S', 'D'], WEEK_EN = ['M', 'T', 'W', 'T', 'F', 'S', 'S'];
const mondayOf = d => { const m = new Date(d.getFullYear(), d.getMonth(), d.getDate()); m.setDate(m.getDate() - (m.getDay() + 6) % 7); return m; };
def('habits', 330, w => `${head(tr(w, 'Hábitos', 'Habits'), `<span class="pk-sub pk-week"></span>`)}
    <div class="pk-hb-grid"></div>`,
(card, w, now) => {
    const names = load(w, 'names', tr(w, 'Leer|Ejercicio|Agua', 'Read|Exercise|Water').split('|'));
    const done = load(w, 'done', {});
    const mon = mondayOf(now), days = [...Array(7)].map((_, i) => { const d = new Date(mon); d.setDate(mon.getDate() + i); return d; });
    const streak = h => { let n = 0; const d = new Date(now); if (!done[`${h}:${dayKey(d)}`]) d.setDate(d.getDate() - 1); while (done[`${h}:${dayKey(d)}`]) { n++; d.setDate(d.getDate() - 1); } return n; };
    const key = JSON.stringify([names, done, dayKey(now)]);
    const grid = card.querySelector('.pk-hb-grid');
    card.querySelector('.pk-week').textContent = `${tr(w, 'Semana', 'Week')} ${days[0].getDate()}–${days[6].getDate()}`;
    if (grid.dataset.v === key || typingIn(card)) return;
    grid.dataset.v = key;
    const wk = isEn(w) ? WEEK_EN : WEEK_ES;
    grid.innerHTML = `<span></span>${wk.map((d, i) => `<span class="pk-hb-d${dayKey(days[i]) === dayKey(now) ? ' today' : ''}">${d}</span>`).join('')}<span class="pk-hb-s">🔥</span>` +
        names.map((n, h) => `<input class="pk-ghost" data-pk-input="name" data-i="${h}" value="${esc(n)}">` +
            days.map(d => `<button class="pk-hb-c${done[`${h}:${dayKey(d)}`] ? ' on' : ''}${d > now ? ' future' : ''}" data-pk="tick" data-h="${h}" data-d="${dayKey(d)}"></button>`).join('') +
            `<b class="pk-hb-s">${streak(h)}</b>`).join('');
}, {
    act: {
        tick: (card, w, b) => { if (b.classList.contains('future')) return; const done = load(w, 'done', {}); const k = `${b.dataset.h}:${b.dataset.d}`; if (done[k]) delete done[k]; else done[k] = 1; save(w, 'done', done); },
        name: (card, w, t) => { const names = load(w, 'names', tr(w, 'Leer|Ejercicio|Agua', 'Read|Exercise|Water').split('|')); names[+t.dataset.i] = t.value; save(w, 'names', names); },
    }
});

// Timer: pick minutes, start; it rings and flashes when it reaches zero.
const timers = {};
def('timer', 270, w => `${head(tr(w, 'Temporizador', 'Timer'))}
    <div class="pk-big pk-tm-time">05:00</div>
    <div class="pk-chips">${[1, 5, 10, 15, 30, 60].map(m => `<button class="pk-chip" data-pk="set" data-m="${m}">${m < 60 ? m + ' min' : '1 h'}</button>`).join('')}</div>
    <div class="pk-btns"><button class="pk-btn pk-main" data-pk="go"></button><button class="pk-btn" data-pk="reset">${gl('E72C')}</button></div>`,
(card, w) => {
    const s = (timers[w.Id] ??= { total: 300, left: 300, run: false, end: 0 });
    if (s.run) {
        s.left = (s.end - Date.now()) / 1000;
        if (s.left <= 0) { s.run = false; s.left = 0; flash(card); beep(988, 0.18, 4, 0.3); }
    }
    card.querySelector('.pk-tm-time').textContent = mmss(s.left);
    card.querySelector('[data-pk="go"]').innerHTML = s.run ? gl('E769') : gl('E768');
    card.classList.toggle('pk-done', !s.run && s.left <= 0);
    card.querySelectorAll('.pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.m * 60 === s.total));
}, {
    act: {
        set: (card, w, b) => { timers[w.Id] = { total: +b.dataset.m * 60, left: +b.dataset.m * 60, run: false, end: 0 }; },
        go: (card, w) => { const s = timers[w.Id]; if (!s) return; if (s.left <= 0) s.left = s.total; if (s.run) { s.left = (s.end - Date.now()) / 1000; s.run = false; } else { audio(); s.end = Date.now() + s.left * 1000; s.run = true; } },
        reset: (card, w) => { const s = timers[w.Id]; if (s) { s.left = s.total; s.run = false; } },
    }
});

// Stopwatch with laps (hundredths drawn every frame while it runs).
const watches = {};
def('stopwatch', 270, w => `${head(tr(w, 'Cronómetro', 'Stopwatch'))}
    <div class="pk-big pk-sw-time">00:00<small>.00</small></div>
    <div class="pk-btns"><button class="pk-btn pk-main" data-pk="go"></button><button class="pk-btn" data-pk="lap">${tr(w, 'Vuelta', 'Lap')}</button><button class="pk-btn" data-pk="reset">${gl('E72C')}</button></div>
    <div class="pk-laps"></div>`,
(card, w) => {
    const s = (watches[w.Id] ??= { acc: 0, start: 0, laps: [] });
    card.querySelector('[data-pk="go"]').innerHTML = s.start ? gl('E769') : gl('E768');
    const laps = card.querySelector('.pk-laps'), key = s.laps.join();
    if (laps.dataset.v !== key) {
        laps.dataset.v = key;
        laps.innerHTML = s.laps.slice(-4).reverse().map((t, i) => `<div class="pk-row"><span class="pk-grow">${tr(w, 'Vuelta', 'Lap')} ${s.laps.length - i}</span><b>${swText(t)}</b></div>`).join('');
    }
    PK.stopwatch.fast(card, w);
}, {
    fast: (card, w) => {
        const s = watches[w.Id]; if (!s) return;
        const t = s.acc + (s.start ? performance.now() - s.start : 0);
        const el = card.querySelector('.pk-sw-time'), v = swText(t);
        if (el.dataset.v !== v) { el.dataset.v = v; el.innerHTML = v.replace(/(\.\d\d)$/, '<small>$1</small>'); }
    },
    act: {
        go: (card, w) => { const s = watches[w.Id]; if (s.start) { s.acc += performance.now() - s.start; s.start = 0; } else s.start = performance.now(); },
        lap: (card, w) => { const s = watches[w.Id]; const t = s.acc + (s.start ? performance.now() - s.start : 0); if (t > 0) s.laps.push(t); },
        reset: (card, w) => { watches[w.Id] = { acc: 0, start: 0, laps: [] }; },
    }
});
function swText(ms) { const cs = Math.floor(ms / 10); return `${pad(Math.floor(cs / 6000))}:${pad(Math.floor(cs / 100) % 60)}.${pad(cs % 100)}`; }

// Day plan: the hours around now with what you planned for each; a line marks the present. Starts empty every day.
def('dayplan', 300, w => `${head(tr(w, 'Agenda de hoy', "Today's plan"), '<span class="pk-sub pk-dp-date"></span>')}<div class="pk-dp"></div>`,
(card, w, now) => {
    const plan = load(w, 'plan:' + dayKey(now), {});
    const h0 = clamp(now.getHours() - 1, 0, 18);
    const key = `${h0}|${JSON.stringify(plan)}`;
    const box = card.querySelector('.pk-dp');
    card.querySelector('.pk-dp-date').textContent = now.toLocaleDateString(lang(w), { weekday: 'long', day: 'numeric' });
    if (box.dataset.v !== key && !typingIn(card)) {
        box.dataset.v = key;
        box.innerHTML = [...Array(6)].map((_, i) => { const h = h0 + i; return `<div class="pk-dp-row" data-h="${h}"><span class="pk-dp-h">${pad(h)}:00</span><input class="pk-ghost" data-pk-input="plan" data-h="${h}" value="${esc(plan[h] || '')}" placeholder="—"></div>`; }).join('') + '<i class="pk-dp-now"></i>';
    }
    const row = box.querySelector(`[data-h="${now.getHours()}"]`), line = box.querySelector('.pk-dp-now');
    if (row && line) { line.style.top = `${row.offsetTop + row.offsetHeight * now.getMinutes() / 60}px`; line.style.display = ''; } else if (line) line.style.display = 'none';
    box.querySelectorAll('.pk-dp-row').forEach(r => r.classList.toggle('now', +r.dataset.h === now.getHours()));
}, { act: { plan: (card, w, t) => { const k = 'plan:' + dayKey(); const p = load(w, k, {}); p[t.dataset.h] = t.value; save(w, k, p); } } });

// Countdown to your own date: the name and the date are edited in place.
def('deadline', 270, w => `<input class="pk-ghost pk-title-in" data-pk-input="name" placeholder="${tr(w, 'Nombre del evento', 'Event name')}">
    <div class="pk-big pk-dl-days"></div><div class="pk-sub pk-dl-rest"></div>
    <div class="pk-bar"><i></i></div><input class="pk-in pk-date" type="date" data-pk-change="date">`,
(card, w, now) => {
    const st = load(w, 'st', null) || (() => { const d = new Date(now); d.setDate(d.getDate() + 30); const s = { name: tr(w, 'Entrega del proyecto', 'Project due'), date: dayKey(d), from: dayKey(now) }; save(w, 'st', s); return s; })();
    const nameIn = card.querySelector('.pk-title-in'), dateIn = card.querySelector('.pk-date');
    if (document.activeElement !== nameIn) nameIn.value = st.name;
    if (document.activeElement !== dateIn) dateIn.value = st.date;
    const end = new Date(st.date + 'T00:00'), from = new Date(st.from + 'T00:00'), ms = end - now;
    const days = Math.ceil(ms / 86400000);
    card.querySelector('.pk-dl-days').textContent = ms > 0 ? days : '0';
    card.querySelector('.pk-dl-rest').textContent = ms > 0 ? `${days === 1 ? tr(w, 'día', 'day') : tr(w, 'días', 'days')} · ${end.toLocaleDateString(lang(w), { weekday: 'long', day: 'numeric', month: 'long' })}` : tr(w, '¡Es hoy o ya pasó!', 'It is today or it has passed!');
    card.querySelector('.pk-bar i').style.width = `${clamp((now - from) / Math.max(1, end - from), 0, 1) * 100}%`;
}, {
    act: {
        name: (card, w, t) => { const s = load(w, 'st', {}); s.name = t.value; save(w, 'st', s); },
        date: (card, w, t) => { const s = load(w, 'st', {}); s.date = t.value; s.from = dayKey(); save(w, 'st', s); },
    }
});

// Workday: how much of your working hours has gone and how much is left (start and end are editable).
def('workday', 300, w => `${head(tr(w, 'Jornada', 'Workday'), `<span class="pk-times"><input class="pk-ghost pk-time" type="time" data-pk-change="from"> – <input class="pk-ghost pk-time" type="time" data-pk-change="to"></span>`)}
    <div class="pk-wd-left pk-mid"></div><div class="pk-bar pk-bar-big"><i></i></div><div class="pk-sub pk-wd-sub"></div>`,
(card, w, now) => {
    const st = load(w, 'st', { from: '09:00', to: '18:00' });
    const [a, b] = card.querySelectorAll('.pk-time');
    if (document.activeElement !== a) a.value = st.from;
    if (document.activeElement !== b) b.value = st.to;
    const at = s => { const [h, m] = s.split(':').map(Number); const d = new Date(now); d.setHours(h, m, 0, 0); return d; };
    const start = at(st.from), end = at(st.to), weekend = now.getDay() === 0 || now.getDay() === 6;
    const p = clamp((now - start) / Math.max(1, end - start), 0, 1);
    card.querySelector('.pk-bar i').style.width = `${p * 100}%`;
    card.querySelector('.pk-wd-left').textContent = weekend ? tr(w, 'Fin de semana', 'Weekend') : now < start ? tr(w, `Empiezas en ${dur(w, (start - now) / 1000)}`, `Starts in ${dur(w, (start - now) / 1000)}`)
        : now > end ? tr(w, 'Jornada terminada', 'Done for today') : tr(w, `Quedan ${dur(w, (end - now) / 1000)}`, `${dur(w, (end - now) / 1000)} to go`);
    card.querySelector('.pk-wd-sub').textContent = weekend ? tr(w, 'Descansa, el lunes seguimos.', 'Rest, back on Monday.') : `${Math.round(p * 100)}% ${tr(w, 'de la jornada', 'of the day')}`;
}, {
    act: {
        from: (card, w, t) => { const s = load(w, 'st', { from: '09:00', to: '18:00' }); s.from = t.value || s.from; save(w, 'st', s); },
        to: (card, w, t) => { const s = load(w, 'st', { from: '09:00', to: '18:00' }); s.to = t.value || s.to; save(w, 'st', s); },
    }
});

// Kanban: to do, doing, done. The arrow moves a card to the next column.
def('kanban', 380, w => `${head('Kanban')}<div class="pk-kb"></div><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Nueva tarjeta y Enter…', 'New card, then Enter…')}">`,
(card, w) => {
    const cards = list(w, 'cards', [{ t: tr(w, 'Diseñar portada', 'Design cover'), c: 0 }, { t: tr(w, 'Revisar textos', 'Proofread'), c: 1 }, { t: tr(w, 'Enviar propuesta', 'Send proposal'), c: 2 }, { t: tr(w, 'Preparar reunión', 'Prepare meeting'), c: 0 }]);
    const key = JSON.stringify(cards), box = card.querySelector('.pk-kb');
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    const cols = isEn(w) ? ['To do', 'Doing', 'Done'] : ['Por hacer', 'Haciendo', 'Hecho'];
    box.innerHTML = cols.map((name, c) => `<div class="pk-kb-col"><div class="pk-kb-h">${name} <b>${cards.filter(x => x.c === c).length}</b></div>` +
        cards.map((x, i) => x.c !== c ? '' : `<div class="pk-kb-card"><span>${esc(x.t)}</span><button class="pk-x" data-pk="${c < 2 ? 'next' : 'del'}" data-i="${i}">${gl(c < 2 ? 'E72A' : 'E711')}</button></div>`).join('') + '</div>').join('');
}, {
    act: {
        add: (card, w, t) => { if (!t.value.trim()) return; const c = list(w, 'cards', []); c.push({ t: t.value.trim(), c: 0 }); save(w, 'cards', c); t.value = ''; },
        next: (card, w, b) => { const c = list(w, 'cards', []); if (c[+b.dataset.i]) c[+b.dataset.i].c++; save(w, 'cards', c); },
        del: (card, w, b) => { const c = list(w, 'cards', []); c.splice(+b.dataset.i, 1); save(w, 'cards', c); },
    }
});

// Daily routine: the same checklist every day, unticked each morning, with today's progress.
def('routine', 290, w => `<div class="pk-rt-top">${ring(26)}<div><div class="pk-title">${tr(w, 'Rutina de hoy', "Today's routine")}</div><div class="pk-sub pk-rt-sub"></div></div></div>
    <div class="pk-list pk-rt-list"></div><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Añadir paso y Enter…', 'Add a step, then Enter…')}">`,
(card, w, now) => {
    const steps = list(w, 'steps', tr(w, 'Tender la cama|Desayunar|20 min de ejercicio|Leer 10 páginas', 'Make the bed|Breakfast|20 min workout|Read 10 pages').split('|'));
    const done = load(w, 'done:' + dayKey(now), []);
    const n = steps.filter((_, i) => done.includes(i)).length;
    setRing(card.querySelector('.pk-ring'), steps.length ? n / steps.length : 0);
    card.querySelector('.pk-rt-sub').textContent = `${n} ${tr(w, 'de', 'of')} ${steps.length}`;
    const key = JSON.stringify([steps, done]), box = card.querySelector('.pk-rt-list');
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = steps.map((s, i) => `<div class="pk-row${done.includes(i) ? ' done' : ''}"><button class="pk-check" data-pk="tick" data-i="${i}"></button><span class="pk-grow">${esc(s)}</span><button class="pk-x" data-pk="del" data-i="${i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        tick: (card, w, b) => { const k = 'done:' + dayKey(); const d = load(w, k, []); const i = +b.dataset.i; save(w, k, d.includes(i) ? d.filter(x => x !== i) : [...d, i]); },
        add: (card, w, t) => { if (!t.value.trim()) return; const s = list(w, 'steps', []); s.push(t.value.trim()); save(w, 'steps', s); t.value = ''; },
        del: (card, w, b) => { const s = list(w, 'steps', []); s.splice(+b.dataset.i, 1); save(w, 'steps', s); save(w, 'done:' + dayKey(), []); },
    }
});

// Next meeting: its name, time and link; it counts down and lights up five minutes before.
def('meeting', 290, w => `${head(tr(w, 'Próxima reunión', 'Next meeting'), `<input class="pk-ghost pk-time" type="time" data-pk-change="time">`)}
    <input class="pk-ghost pk-title-in" data-pk-input="name" placeholder="${tr(w, 'Nombre de la reunión', 'Meeting name')}">
    <div class="pk-mid pk-mt-when"></div>
    <div class="pk-row2"><input class="pk-in" data-pk-input="link" placeholder="${tr(w, 'Enlace (Meet, Zoom, Teams)', 'Link (Meet, Zoom, Teams)')}"><button class="pk-btn pk-main" data-pk="join">${tr(w, 'Unirse', 'Join')}</button></div>`,
(card, w, now) => {
    const st = list(w, 'st', { name: tr(w, 'Reunión de equipo', 'Team sync'), time: '15:00', link: '', ex: true });
    const [nm, ln] = [card.querySelector('.pk-title-in'), card.querySelector('.pk-row2 .pk-in')], tm = card.querySelector('.pk-time');
    if (document.activeElement !== nm) nm.value = st.name;
    if (document.activeElement !== ln) ln.value = st.link;
    if (document.activeElement !== tm) tm.value = st.time;
    const [h, m] = st.time.split(':').map(Number), at = new Date(now); at.setHours(h, m, 0, 0);
    const mins = (at - now) / 60000;
    card.classList.toggle('pk-soon', mins <= 5 && mins > -30);
    card.querySelector('.pk-mt-when').textContent = mins > 0 ? tr(w, `Empieza en ${dur(w, mins * 60)}`, `Starts in ${dur(w, mins * 60)}`) : mins > -60 ? tr(w, 'En curso', 'In progress') : tr(w, 'Ya terminó por hoy', 'Over for today');
    if (!st.ex && mins <= 5 && mins > 4.98) { flash(card); beep(660, 0.2, 2); }
}, {
    act: {
        name: (card, w, t) => { const s = load(w, 'st', {}); s.name = t.value; s.ex = false; save(w, 'st', s); },
        link: (card, w, t) => { const s = load(w, 'st', {}); s.link = t.value.trim(); s.ex = false; save(w, 'st', s); },
        time: (card, w, t) => { const s = load(w, 'st', {}); s.time = t.value || '15:00'; s.ex = false; save(w, 'st', s); },
        join: (card, w) => { const l = (load(w, 'st', {}).link || '').trim(); if (/^https?:\/\//i.test(l)) open(l); },
    }
});

// Counter: glasses, reps, pages… plus and minus.
def('counter', 230, w => `<input class="pk-ghost pk-title-in" data-pk-input="name">
    <div class="pk-big pk-ct-n">0</div>
    <div class="pk-btns"><button class="pk-btn" data-pk="minus">−</button><button class="pk-btn pk-main" data-pk="plus">+</button><button class="pk-btn" data-pk="zero">${gl('E72C')}</button></div>`,
(card, w) => {
    const nm = card.querySelector('.pk-title-in');
    if (document.activeElement !== nm) nm.value = load(w, 'name', tr(w, 'Contador', 'Counter'));
    card.querySelector('.pk-ct-n').textContent = load(w, 'n', 0);
}, {
    act: {
        name: (card, w, t) => save(w, 'name', t.value),
        plus: (card, w) => save(w, 'n', load(w, 'n', 0) + 1),
        minus: (card, w) => save(w, 'n', load(w, 'n', 0) - 1),
        zero: (card, w) => save(w, 'n', 0),
    }
});

// Intention of the day: one sentence that guides the day.
def('intention', 330, w => `<div class="pk-sub pk-in-date"></div><div class="pk-title pk-caps">${tr(w, 'Mi intención para hoy', 'My intention for today')}</div>
    <textarea class="pk-quote-in" rows="2" data-pk-input="text" placeholder="${tr(w, '¿Qué quieres lograr hoy?', 'What do you want to achieve today?')}"></textarea>`,
(card, w, now) => {
    card.querySelector('.pk-in-date').textContent = now.toLocaleDateString(lang(w), { weekday: 'long', day: 'numeric', month: 'long' });
    const ta = card.querySelector('textarea');
    if (document.activeElement !== ta) ta.value = load(w, 'text:' + dayKey(now), tr(w, 'Avanzar sin prisa y terminar lo importante.', 'Move steadily and finish what matters.'));
}, { act: { text: (card, w, t) => save(w, 'text:' + dayKey(), t.value) } });

// Reminders: a text and a time; at that time it rings once and lights up.
def('reminders', 300, w => `${head(tr(w, 'Recordatorios', 'Reminders'))}<div class="pk-list pk-rm-list"></div>
    <div class="pk-row2"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Recordarme…', 'Remind me…')}"><input class="pk-in pk-time-in" type="time" value="18:00"></div>`,
(card, w, now) => {
    const items = list(w, 'items', [{ t: tr(w, 'Sacar la basura', 'Take out the trash'), at: '20:00', rang: '', ex: true }]);
    const nowHm = `${pad(now.getHours())}:${pad(now.getMinutes())}`;
    let changed = false;
    items.forEach(i => { if (!i.ex && i.at <= nowHm && i.rang !== dayKey(now)) { i.rang = dayKey(now); changed = true; flash(card); beep(784, 0.2, 3); } });
    if (changed) save(w, 'items', items);
    const key = JSON.stringify(items) + nowHm, box = card.querySelector('.pk-rm-list');
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    items.sort((a, b) => a.at.localeCompare(b.at));
    box.innerHTML = items.length ? items.map((i, n) => `<div class="pk-row${i.rang === dayKey(now) ? ' due' : ''}"><b class="pk-at">${i.at}</b><span class="pk-grow">${esc(i.t)}</span><button class="pk-x" data-pk="del" data-i="${n}">${gl('E711')}</button></div>`).join('')
        : `<div class="pk-empty">${tr(w, 'Sin recordatorios.', 'No reminders.')}</div>`;
}, {
    act: {
        add: (card, w, t) => { if (!t.value.trim()) return; const items = list(w, 'items', []); const at = card.querySelector('.pk-time-in').value || '18:00'; const now = new Date(); items.push({ t: t.value.trim(), at, rang: at <= `${pad(now.getHours())}:${pad(now.getMinutes())}` ? dayKey(now) : '' }); save(w, 'items', items.sort((a, b) => a.at.localeCompare(b.at))); t.value = ''; },
        del: (card, w, b) => { const items = list(w, 'items', []).sort((a, b) => a.at.localeCompare(b.at)); items.splice(+b.dataset.i, 1); save(w, 'items', items); },
    }
});

// Goals of the month: three goals, each in ten steps.
def('goals', 300, w => `${head(tr(w, 'Metas del mes', 'Monthly goals'), '<span class="pk-sub pk-gl-month"></span>')}<div class="pk-gl-list"></div>`,
(card, w, now) => {
    const mk = `${now.getFullYear()}-${now.getMonth()}`;
    const goals = list(w, 'g', tr(w, 'Ahorrar|Correr 40 km|Terminar un libro', 'Save money|Run 40 km|Finish a book').split('|').map(n => ({ n, v: 3 })));
    const prog = load(w, 'p:' + mk, null) || goals.map(g => g.v);
    card.querySelector('.pk-gl-month').textContent = now.toLocaleDateString(lang(w), { month: 'long' });
    const key = JSON.stringify([goals.map(g => g.n), prog]), box = card.querySelector('.pk-gl-list');
    if (box.dataset.v === key || typingIn(card)) return;
    box.dataset.v = key;
    box.innerHTML = goals.map((g, i) => `<div class="pk-gl-item"><div class="pk-row"><input class="pk-ghost pk-grow" data-pk-input="name" data-i="${i}" value="${esc(g.n)}"><button class="pk-x" data-pk="dn" data-i="${i}">−</button><b>${prog[i] * 10}%</b><button class="pk-x" data-pk="up" data-i="${i}">+</button></div><div class="pk-bar"><i style="width:${prog[i] * 10}%"></i></div></div>`).join('');
}, {
    act: {
        up: (card, w, b) => step(w, +b.dataset.i, 1), dn: (card, w, b) => step(w, +b.dataset.i, -1),
        name: (card, w, t) => { const g = load(w, 'g', []); if (g[+t.dataset.i]) g[+t.dataset.i].n = t.value; save(w, 'g', g); },
    }
});
function step(w, i, d) {
    const now = new Date(), mk = `${now.getFullYear()}-${now.getMonth()}`;
    const goals = load(w, 'g', tr(w, 'Ahorrar|Correr 40 km|Terminar un libro', 'Save money|Run 40 km|Finish a book').split('|').map(n => ({ n, v: 3 })));
    save(w, 'g', goals);
    const p = load(w, 'p:' + mk, null) || goals.map(g => g.v);
    p[i] = clamp((p[i] || 0) + d, 0, 10);
    save(w, 'p:' + mk, p);
}

// Priorities (Eisenhower matrix): do, plan, delegate, drop.
def('matrix', 380, w => `${head(tr(w, 'Prioridades', 'Priorities'))}<div class="pk-mx"></div>`,
(card, w) => {
    const q = list(w, 'q', isEn(w) ? [['Client deadline'], ['Plan the quarter'], ['Book the venue'], ['Sort old emails']] : [['Entrega al cliente'], ['Planear el trimestre'], ['Reservar el salón'], ['Ordenar correos viejos']]);
    const key = JSON.stringify(q), box = card.querySelector('.pk-mx');
    if (box.dataset.v === key || typingIn(card)) return;
    box.dataset.v = key;
    const names = isEn(w) ? ['Do now', 'Plan', 'Delegate', 'Drop'] : ['Hacer ya', 'Planificar', 'Delegar', 'Eliminar'];
    const subs = isEn(w) ? ['Urgent · important', 'Important', 'Urgent', 'Neither'] : ['Urgente · importante', 'Importante', 'Urgente', 'Ni una ni otra'];
    box.innerHTML = names.map((n, i) => `<div class="pk-mx-q q${i}"><div class="pk-mx-h">${n}<small>${subs[i]}</small></div>` +
        q[i].map((t, j) => `<div class="pk-mx-i"><span>${esc(t)}</span><button class="pk-x" data-pk="del" data-q="${i}" data-j="${j}">${gl('E711')}</button></div>`).join('') +
        `<input class="pk-ghost" data-pk-enter="add" data-q="${i}" placeholder="+"></div>`).join('');
}, {
    act: {
        add: (card, w, t) => { if (!t.value.trim()) return; const q = load(w, 'q', [[], [], [], []]); q[+t.dataset.q].push(t.value.trim()); save(w, 'q', q); t.value = ''; card.querySelector('.pk-mx').dataset.v = ''; t.blur(); },
        del: (card, w, b) => { const q = load(w, 'q', [[], [], [], []]); q[+b.dataset.q].splice(+b.dataset.j, 1); save(w, 'q', q); },
    }
});

// ================= Shortcuts =================
const tiles = (items, cls = '') => `<div class="pk-tiles ${cls}">${items.map(([name, target, icon, color]) => `<button class="pk-tile" data-pk="go" data-t="${esc(target)}" title="${esc(name)}"><span class="pk-tile-i" style="${color ? `background:${color}` : ''}">${icon}</span><span>${esc(name)}</span></button>`).join('')}</div>`;
const goAct = { go: (card, w, b) => open(b.dataset.t) };
const letter = (l) => `<b>${l}</b>`;

def('quicklinks', 320, w => `${head(tr(w, 'Accesos web', 'Web shortcuts'))}${tiles([
    ['Gmail', 'https://mail.google.com', letter('M'), '#d64b3b'], ['YouTube', 'https://www.youtube.com', letter('▶'), '#e33'],
    ['Drive', 'https://drive.google.com', letter('D'), '#1f8f4e'], [tr(w, 'Calendario', 'Calendar'), 'https://calendar.google.com', letter('31'), '#2f6fe0'],
    ['WhatsApp', 'https://web.whatsapp.com', letter('W'), '#1ea952'], ['Maps', 'https://maps.google.com', letter('◎'), '#2b9d74'],
    ['Outlook', 'https://outlook.live.com', letter('O'), '#1565c0'], ['Netflix', 'https://www.netflix.com', letter('N'), '#b0060f']])}`, null, { act: goAct });

def('launcher', 320, w => `${head(tr(w, 'Apps de Windows', 'Windows apps'))}${tiles([
    [tr(w, 'Archivos', 'Files'), 'explorer', gl('EC50')], [tr(w, 'Calculadora', 'Calculator'), 'calc.exe', gl('E8EF')],
    [tr(w, 'Bloc de notas', 'Notepad'), 'notepad.exe', gl('E70F')], ['Terminal', 'wt.exe', gl('E756')],
    [tr(w, 'Recortes', 'Snipping'), 'ms-screenclip:', gl('E722')], [tr(w, 'Tareas', 'Task Mgr'), 'taskmgr.exe', gl('E9D9')],
    ['Paint', 'mspaint.exe', gl('E790')], [tr(w, 'Ajustes', 'Settings'), 'ms-settings:', gl('E713')]], 'pk-tiles-mono')}`, null, { act: goAct });

const ENGINES = [['Google', 'https://www.google.com/search?q='], ['YouTube', 'https://www.youtube.com/results?search_query='], ['Wikipedia', 'https://es.wikipedia.org/w/index.php?search='], ['Maps', 'https://www.google.com/maps/search/']];
def('websearch', 340, w => `<div class="pk-search">${gl('E721')}<input class="pk-in" data-pk-enter="go" placeholder="${tr(w, 'Buscar en la web…', 'Search the web…')}"></div>
    <div class="pk-chips">${ENGINES.map(([n], i) => `<button class="pk-chip" data-pk="eng" data-i="${i}">${n}</button>`).join('')}</div>`,
(card, w) => { const e = load(w, 'eng', 0); card.querySelectorAll('.pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.i === e)); },
{ act: { eng: (card, w, b) => save(w, 'eng', +b.dataset.i), go: (card, w, t) => { if (!t.value.trim()) return; open(ENGINES[load(w, 'eng', 0)][1] + encodeURIComponent(t.value.trim())); t.value = ''; t.blur(); } } });

def('winsettings', 320, w => `${head(tr(w, 'Ajustes rápidos', 'Quick settings'))}${tiles([
    ['Wi-Fi', 'ms-settings:network-wifi', gl('E701')], ['Bluetooth', 'ms-settings:bluetooth', gl('E702')],
    [tr(w, 'Pantalla', 'Display'), 'ms-settings:display', gl('E7F4')], [tr(w, 'Sonido', 'Sound'), 'ms-settings:sound', gl('E767')],
    [tr(w, 'Energía', 'Power'), 'ms-settings:powersleep', gl('E945')], ['Windows Update', 'ms-settings:windowsupdate', gl('E895')],
    ['Apps', 'ms-settings:appsfeatures', gl('E71D')], [tr(w, 'Personalizar', 'Personalize'), 'ms-settings:personalization', gl('E790')]], 'pk-tiles-mono')}`, null, { act: goAct });

def('places', 320, w => `${head(tr(w, 'Mis carpetas', 'My places'))}${tiles([
    [tr(w, 'Descargas', 'Downloads'), 'shell:Downloads', gl('E896')], [tr(w, 'Documentos', 'Documents'), 'shell:Personal', gl('E8A5')],
    [tr(w, 'Escritorio', 'Desktop'), 'shell:Desktop', gl('E7F4')], [tr(w, 'Imágenes', 'Pictures'), 'shell:My Pictures', gl('E91B')],
    [tr(w, 'Música', 'Music'), 'shell:My Music', gl('E8D6')], [tr(w, 'Vídeos', 'Videos'), 'shell:My Video', gl('E714')],
    [tr(w, 'Este equipo', 'This PC'), 'shell:MyComputerFolder', gl('E7F8')], [tr(w, 'Papelera', 'Recycle bin'), 'shell:RecycleBinFolder', gl('E74D')]], 'pk-tiles-mono')}`, null, { act: goAct });

def('aitools', 320, w => `${head(tr(w, 'Asistentes de IA', 'AI assistants'))}${tiles([
    ['ChatGPT', 'https://chatgpt.com', letter('G'), '#10a37f'], ['Claude', 'https://claude.ai', letter('C'), '#c96442'],
    ['Gemini', 'https://gemini.google.com', letter('✦'), '#4f7be8'], ['Copilot', 'https://copilot.microsoft.com', letter('C'), '#2b7de9'],
    ['Perplexity', 'https://www.perplexity.ai', letter('P'), '#1f8a8a'], ['DeepL', 'https://www.deepl.com/translator', letter('D'), '#0f2b46']], 'pk-tiles-3')}`, null, { act: goAct });

// ================= System =================
const live = { live: true };
const cpuName = () => (info()?.Cpu || '').replace(/\(R\)|\(TM\)|CPU|Processor|\d+th Gen|with Radeon Graphics/gi, '').replace(/@.*$/, '').replace(/\s+/g, ' ').trim();

def('cpugraph', 300, w => `${head('CPU', '<b class="pk-mid pk-v"></b>')}<canvas class="pk-spark" width="560" height="120"></canvas><div class="pk-sub pk-cpu-name"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    card.querySelector('.pk-v').textContent = `${s.Cpu}%`;
    card.querySelector('.pk-cpu-name').textContent = cpuName() || tr(w, 'Procesador', 'Processor');
    spark(card.querySelector('canvas'), (hist.cpu || []).slice(-60), 100);
}, live);

def('ramgraph', 300, w => `${head(tr(w, 'Memoria', 'Memory'), '<b class="pk-mid pk-v"></b>')}<div class="pk-bar pk-bar-big"><i></i></div><canvas class="pk-spark" width="560" height="90"></canvas><div class="pk-sub pk-ram-sub"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    card.querySelector('.pk-v').textContent = `${s.RamUsedGb} / ${s.RamTotalGb} GB`;
    card.querySelector('.pk-bar i').style.width = `${s.Ram}%`;
    card.querySelector('.pk-ram-sub').textContent = `${s.Ram}% ${tr(w, 'en uso', 'in use')} · ${(s.RamTotalGb - s.RamUsedGb).toFixed(1)} GB ${tr(w, 'libres', 'free')}`;
    spark(card.querySelector('canvas'), (hist.ram || []).slice(-60), 100);
}, live);

def('diskspace', 280, w => `<div class="pk-flex">${ring(40, 'pk-ring-big')}<div><div class="pk-title">${tr(w, 'Disco del sistema', 'System disk')}</div><div class="pk-big pk-dk-free"></div><div class="pk-sub pk-dk-sub"></div></div></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    setRing(card.querySelector('.pk-ring'), s.Disk / 100);
    card.classList.toggle('pk-warn', s.Disk >= 90);
    card.querySelector('.pk-dk-free').textContent = `${Math.round(s.DiskFreeGb)} GB`;
    card.querySelector('.pk-dk-sub').textContent = `${tr(w, 'libres de', 'free of')} ${Math.round(s.DiskTotalGb)} GB · ${s.Disk}% ${tr(w, 'usado', 'used')}`;
}, live);

def('netspeed', 300, w => `${head(tr(w, 'Red', 'Network'))}<div class="pk-net"><div><small>${gl('E74B')} ${tr(w, 'Bajada', 'Down')}</small><b class="pk-dn"></b></div><div><small>${gl('E74A')} ${tr(w, 'Subida', 'Up')}</small><b class="pk-up"></b></div></div>
    <div class="pk-stack"><canvas class="pk-spark pk-c-dn" width="560" height="110"></canvas><canvas class="pk-spark pk-c-up" width="560" height="110"></canvas></div>`,
(card) => {
    const s = sys(); if (!s) return;
    card.querySelector('.pk-dn').textContent = bytesRate(s.NetDown || 0);
    card.querySelector('.pk-up').textContent = bytesRate(s.NetUp || 0);
    const mx = Math.max(65536, ...(hist.down || [0]), ...(hist.up || [0]));
    spark(card.querySelector('.pk-c-dn'), hist.down || [], mx);
    spark(card.querySelector('.pk-c-up'), hist.up || [], mx, null, false);
}, live);

def('batterypro', 280, w => `<div class="pk-bat"><div class="pk-bat-body"><i></i><span class="pk-bat-pct"></span></div><b class="pk-bat-tip"></b></div>
    <div class="pk-mid pk-bat-state"></div><div class="pk-sub pk-bat-time"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    const has = s.Battery != null, pct = has ? s.Battery : 100;
    card.querySelector('.pk-bat-body i').style.width = `${pct}%`;
    card.querySelector('.pk-bat-pct').textContent = has ? `${pct}%` : tr(w, 'Red', 'AC');
    card.classList.toggle('pk-low', has && pct <= 20 && !s.Charging);
    card.classList.toggle('pk-charging', !!s.Charging);
    card.querySelector('.pk-bat-state').textContent = !has ? tr(w, 'Conectado a la corriente', 'On AC power') : s.Charging ? tr(w, 'Cargando', 'Charging') : tr(w, 'Con batería', 'On battery');
    card.querySelector('.pk-bat-time').textContent = s.BatterySecs > 0 ? tr(w, `Quedan unas ${dur(w, s.BatterySecs)}`, `About ${dur(w, s.BatterySecs)} left`) : has && s.Charging && pct >= 100 ? tr(w, 'Carga completa', 'Fully charged') : '';
}, live);

def('uptime', 280, w => `${head(tr(w, 'Tiempo encendido', 'Uptime'), gl('E7E8'))}<div class="pk-big pk-up-v"></div><div class="pk-sub pk-up-since"></div>`,
(card, w, now) => {
    const s = sys(); if (!s) return;
    card.querySelector('.pk-up-v').textContent = dur(w, s.Uptime);
    const since = new Date(now - s.Uptime * 1000);
    card.querySelector('.pk-up-since').textContent = `${tr(w, 'Desde', 'Since')} ${since.toLocaleDateString(lang(w), { weekday: 'long' })} ${hm(w, since)}${s.Uptime > 7 * 86400 ? tr(w, ' · reinicia de vez en cuando', ' · restart now and then') : ''}`;
}, live);

def('statusbar', 520, w => `<div class="pk-sb">${['CPU', 'RAM', tr(w, 'DISCO', 'DISK'), tr(w, 'RED', 'NET'), 'BAT'].map((n, i) => `<div class="pk-sb-i" data-i="${i}"><small>${n}</small><b></b><div class="pk-bar"><i></i></div></div>`).join('')}</div>`,
(card) => {
    const s = sys(); if (!s) return;
    const v = [[`${s.Cpu}%`, s.Cpu], [`${s.Ram}%`, s.Ram], [`${s.Disk}%`, s.Disk], [bytesRate(s.NetDown || 0), clamp((s.NetDown || 0) / 1048576 * 10, 0, 100)], [s.Battery == null ? 'AC' : `${s.Battery}%`, s.Battery ?? 100]];
    card.querySelectorAll('.pk-sb-i').forEach((el, i) => { el.querySelector('b').textContent = v[i][0]; el.querySelector('i').style.width = `${v[i][1]}%`; });
}, live);

def('mypc', 330, w => `${head(tr(w, 'Mi PC', 'My PC'), '<span class="pk-sub pk-host"></span>')}<div class="pk-spec"></div>`,
(card, w) => {
    const i = info(), s = sys(); if (!i || !s) return;
    card.querySelector('.pk-host').textContent = i.Host || '';
    const rows = [['E7F8', 'Windows', i.Os], ['E9D9', tr(w, 'Procesador', 'CPU'), cpuName()], ['E7F4', tr(w, 'Gráfica', 'GPU'), i.Gpu], ['E8A5', 'RAM', `${s.RamTotalGb} GB`], ['E7F4', tr(w, 'Pantalla', 'Screen'), i.Resolution], ['E74E', tr(w, 'Disco', 'Disk'), `${Math.round(s.DiskTotalGb)} GB`]];
    const box = card.querySelector('.pk-spec'), key = JSON.stringify(rows);
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = rows.map(([, k, v]) => `<div class="pk-row"><span class="pk-k">${k}</span><span class="pk-grow pk-r">${esc(v || '—')}</span></div>`).join('');
}, live);

// Internet: a tiny request every 10 s to see if there is connection and how long it takes.
const pings = {};
async function doPing(id) {
    const p = (pings[id] ??= { ms: [], at: 0, ok: true });
    if (Date.now() - p.at < 10000) return;
    p.at = Date.now();
    const t = performance.now();
    try { await fetch('https://www.gstatic.com/generate_204', { mode: 'no-cors', cache: 'no-store' }); p.ok = true; p.ms.push(Math.round(performance.now() - t)); }
    catch { p.ok = false; p.ms.push(0); }
    if (p.ms.length > 30) p.ms.shift();
}
def('ping', 290, w => `${head('Internet', '<span class="pk-dot-st"></span>')}<div class="pk-big pk-pg-v">—</div><div class="pk-sub pk-pg-s"></div><canvas class="pk-spark" width="540" height="80"></canvas>`,
(card, w) => {
    doPing(w.Id);
    const p = pings[w.Id]; if (!p || !p.ms.length) return;
    const last = p.ms[p.ms.length - 1];
    card.classList.toggle('pk-off', !p.ok);
    card.querySelector('.pk-pg-v').innerHTML = p.ok ? `${last}<small> ms</small>` : tr(w, 'Sin conexión', 'Offline');
    card.querySelector('.pk-pg-s').textContent = !p.ok ? tr(w, 'Revisa el Wi-Fi o el cable', 'Check Wi-Fi or cable') : last < 60 ? tr(w, 'Conexión rápida, ideal para jugar', 'Fast, great for gaming') : last < 150 ? tr(w, 'Conexión normal', 'Normal connection') : tr(w, 'Conexión lenta', 'Slow connection');
    spark(card.querySelector('canvas'), p.ms, Math.max(100, ...p.ms));
});

def('speedo', 300, w => `<svg class="pk-gauge" viewBox="0 0 200 120"><path class="pk-g-t" d="M20 105 A80 80 0 0 1 180 105"/><path class="pk-g-v" d="M20 105 A80 80 0 0 1 180 105"/>
    ${[...Array(11)].map((_, i) => { const a = Math.PI * (1 - i / 10); return `<line class="pk-g-tick" x1="${100 + Math.cos(a) * 66}" y1="${105 - Math.sin(a) * 66}" x2="${100 + Math.cos(a) * 72}" y2="${105 - Math.sin(a) * 72}"/>`; }).join('')}
    <line class="pk-g-needle" x1="100" y1="105" x2="100" y2="40"/><circle cx="100" cy="105" r="6" class="pk-g-hub"/></svg>
    <div class="pk-g-text"><b class="pk-v"></b><span>CPU</span></div><div class="pk-sub pk-g-ram"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    const v = s.Cpu / 100, len = Math.PI * 80;
    card.querySelector('.pk-g-v').style.strokeDasharray = `${(v * len).toFixed(1)} ${len.toFixed(1)}`;
    card.querySelector('.pk-g-needle').setAttribute('transform', `rotate(${-90 + v * 180} 100 105)`);
    card.querySelector('.pk-v').textContent = `${s.Cpu}%`;
    card.querySelector('.pk-g-ram').textContent = `RAM ${s.Ram}% · ${s.RamUsedGb}/${s.RamTotalGb} GB`;
}, live);

def('ramtiles', 280, w => `${head(tr(w, 'Memoria en bloques', 'Memory tiles'), '<b class="pk-v"></b>')}<div class="pk-tl">${'<i></i>'.repeat(50)}</div><div class="pk-sub pk-tl-s"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    const lit = Math.round(s.Ram / 2);
    card.querySelectorAll('.pk-tl i').forEach((c, i) => { c.className = i < lit ? (i >= 45 ? 'hot' : i >= 37 ? 'warm' : 'on') : ''; });
    card.querySelector('.pk-v').textContent = `${s.Ram}%`;
    card.querySelector('.pk-tl-s').textContent = `${tr(w, 'Cada bloque', 'Each tile')} ≈ ${(s.RamTotalGb / 50).toFixed(2)} GB`;
}, live);

// Battery history: one sample a minute, the last two hours.
def('batterylog', 320, w => `${head(tr(w, 'Historial de batería', 'Battery history'), '<b class="pk-v"></b>')}<canvas class="pk-spark" width="600" height="140"></canvas><div class="pk-sub pk-bl-s"></div>`,
(card, w, now) => {
    const s = sys(); if (!s) return;
    const log = load(w, 'log', []);
    if (s.Battery != null && (!log.length || now - log[log.length - 1].t > 60000)) { log.push({ t: +now, v: s.Battery }); while (log.length > 120) log.shift(); save(w, 'log', log); }
    card.querySelector('.pk-v').textContent = s.Battery == null ? 'AC' : `${s.Battery}%`;
    spark(card.querySelector('canvas'), log.map(x => x.v), 100);
    const first = log[0];
    card.querySelector('.pk-bl-s').textContent = s.Battery == null ? tr(w, 'Este equipo no tiene batería', 'This PC has no battery') : first ? `${tr(w, 'Desde las', 'Since')} ${hm(w, new Date(first.t))}: ${first.v}% → ${s.Battery}%` : '';
}, live);

def('retromon', 340, w => `<div class="pk-crt"><div class="pk-crt-h"><span>CPU <b class="pk-c1"></b></span><span>RAM <b class="pk-c2"></b></span><span class="pk-crt-t"></span></div><canvas width="640" height="200"></canvas></div>`,
(card, w, now) => {
    const s = sys(); if (!s) return;
    card.querySelector('.pk-c1').textContent = `${pad(s.Cpu)}%`;
    card.querySelector('.pk-c2').textContent = `${pad(s.Ram)}%`;
    card.querySelector('.pk-crt-t').textContent = hm(w, now);
    const c = card.querySelector('canvas'), g = c.getContext('2d'), W = c.width, H = c.height;
    g.clearRect(0, 0, W, H);
    g.strokeStyle = 'rgba(80,255,140,0.12)'; g.lineWidth = 1;
    for (let x = 0; x <= W; x += 40) { g.beginPath(); g.moveTo(x, 0); g.lineTo(x, H); g.stroke(); }
    for (let y = 0; y <= H; y += 40) { g.beginPath(); g.moveTo(0, y); g.lineTo(W, y); g.stroke(); }
    const draw = (arr, col) => { const a = arr.slice(-160), st = W / Math.max(1, a.length - 1); g.beginPath(); a.forEach((v, i) => { const y = H - 6 - v / 100 * (H - 12); i ? g.lineTo(i * st, y) : g.moveTo(0, y); }); g.strokeStyle = col; g.lineWidth = 2.5; g.shadowColor = col; g.shadowBlur = 8; g.stroke(); g.shadowBlur = 0; };
    draw(hist.ram || [], '#ffd166'); draw(hist.cpu || [], '#50ff8c');
}, live);

def('pchealth', 320, w => `<div class="pk-flex">${ring(38, 'pk-ring-big')}<div><div class="pk-title">${tr(w, 'Salud del PC', 'PC health')}</div><div class="pk-big pk-hl-score"></div></div></div><div class="pk-list pk-hl-tips"></div>`,
(card, w) => {
    const s = sys(); if (!s) return;
    const tips = [];
    let score = 100;
    if (s.Cpu > 85) { score -= 20; tips.push(tr(w, 'El procesador va al límite: mira qué programa lo usa.', 'CPU is maxed: check which app uses it.')); }
    if (s.Ram > 85) { score -= 25; tips.push(tr(w, 'Memoria casi llena: cierra pestañas o apps.', 'Memory almost full: close tabs or apps.')); } else if (s.Ram > 70) score -= 10;
    if (s.Disk > 90) { score -= 25; tips.push(tr(w, 'Disco casi lleno: vacía Descargas y la Papelera.', 'Disk almost full: empty Downloads and the bin.')); } else if (s.Disk > 80) score -= 10;
    if (s.Battery != null && s.Battery < 20 && !s.Charging) { score -= 10; tips.push(tr(w, 'Batería baja: conecta el cargador.', 'Low battery: plug in.')); }
    if (s.Uptime > 7 * 86400) { score -= 10; tips.push(tr(w, 'Lleva más de una semana encendido: reinícialo.', 'On for over a week: restart it.')); }
    if (!tips.length) tips.push(tr(w, 'Todo en orden. Tu equipo va bien.', 'All good. Your PC is fine.'));
    score = clamp(score, 0, 100);
    setRing(card.querySelector('.pk-ring'), score / 100);
    card.dataset.level = score >= 80 ? 'good' : score >= 55 ? 'mid' : 'bad';
    card.querySelector('.pk-hl-score').textContent = `${score}/100`;
    const box = card.querySelector('.pk-hl-tips'), key = tips.join();
    if (box.dataset.v !== key) { box.dataset.v = key; box.innerHTML = tips.map(t => `<div class="pk-row">${gl('E946')}<span class="pk-grow">${t}</span></div>`).join(''); }
}, live);

// ================= Weather (Open-Meteo, the same data as the other weather widgets) =================
const wx = w => getWeather(w);
const city = w => (w.CityName && w.CityName !== 'Local' ? w.CityName : tr(w, 'Tu zona', 'Your area'));
const wxIcon = code => { const i = WEATHER_CODES.find(c => code <= c[0]) || WEATHER_CODES[WEATHER_CODES.length - 1]; return SVGS[i[3]] || SVGS.sun; };
const wxText = (w, code) => { const i = WEATHER_CODES.find(c => code <= c[0]) || WEATHER_CODES[WEATHER_CODES.length - 1]; return isEn(w) ? i[2] : i[1]; };
const loading = (card, w, sel) => { const x = wx(w); if (x && x.now) return false; card.querySelector(sel).textContent = x && x.failed ? tr(w, 'Sin datos del clima', 'No weather data') : tr(w, 'Cargando…', 'Loading…'); return true; };
const nextHours = (x, n) => { const now = Date.now(); const i = Math.max(0, x.hours.findIndex(h => new Date(h.t).getTime() > now - 3600000)); return x.hours.slice(i, i + n); };

def('suntimes', 300, w => `${head(tr(w, 'Sol', 'Sun'), '<span class="pk-sub pk-city"></span>')}
    <svg class="pk-sun" viewBox="0 0 220 110"><path class="pk-sun-arc" d="M15 100 Q110 -20 205 100"/><line x1="0" y1="100" x2="220" y2="100" class="pk-sun-hz"/><circle r="9" class="pk-sun-dot"/></svg>
    <div class="pk-sun-t"><span>${gl('E706')} <b class="pk-rise"></b></span><span class="pk-sun-mid pk-sub"></span><span><b class="pk-set"></b> ${gl('E708')}</span></div>`,
(card, w, now) => {
    if (loading(card, w, '.pk-sun-mid')) return;
    const x = wx(w), d = x.days[0], rise = new Date(d.rise), set = new Date(d.set);
    card.querySelector('.pk-city').textContent = city(w);
    card.querySelector('.pk-rise').textContent = hm(w, rise);
    card.querySelector('.pk-set').textContent = hm(w, set);
    const p = clamp((now - rise) / (set - rise), 0, 1), day = now >= rise && now <= set;
    const t = p, xx = (1 - t) * (1 - t) * 15 + 2 * (1 - t) * t * 110 + t * t * 205, yy = (1 - t) * (1 - t) * 100 + 2 * (1 - t) * t * -20 + t * t * 100;
    const dot = card.querySelector('.pk-sun-dot'); dot.setAttribute('cx', xx); dot.setAttribute('cy', yy); dot.classList.toggle('night', !day);
    const next = x.days[1] ? new Date(x.days[1].rise) : null;
    card.querySelector('.pk-sun-mid').textContent = day ? tr(w, `${dur(w, (set - now) / 1000)} de luz`, `${dur(w, (set - now) / 1000)} of daylight`)
        : now < rise ? tr(w, `Amanece en ${dur(w, (rise - now) / 1000)}`, `Sunrise in ${dur(w, (rise - now) / 1000)}`) : next ? tr(w, `Amanece en ${dur(w, (next - now) / 1000)}`, `Sunrise in ${dur(w, (next - now) / 1000)}`) : '';
});

def('rainhours', 320, w => `${head(tr(w, 'Lluvia por horas', 'Rain by hour'), '<span class="pk-sub pk-city"></span>')}<div class="pk-hbars"></div><div class="pk-sub pk-rh-s"></div>`,
(card, w) => {
    if (loading(card, w, '.pk-rh-s')) return;
    const x = wx(w), hs = nextHours(x, 12);
    card.querySelector('.pk-city').textContent = city(w);
    const box = card.querySelector('.pk-hbars'), key = JSON.stringify(hs.map(h => h.pop));
    if (box.dataset.v !== key) {
        box.dataset.v = key;
        box.innerHTML = hs.map(h => `<div class="pk-hb"><small>${h.pop}%</small><i style="height:${Math.max(3, h.pop)}%"></i><span>${new Date(h.t).getHours()}h</span></div>`).join('');
    }
    const wet = hs.find(h => h.pop >= 50);
    card.querySelector('.pk-rh-s').textContent = wet ? tr(w, `Lluvia probable hacia las ${new Date(wet.t).getHours()}:00`, `Rain likely around ${new Date(wet.t).getHours()}:00`) : tr(w, 'Sin lluvia a la vista en 12 horas', 'No rain in the next 12 hours');
});

def('temphours', 340, w => `${head(tr(w, 'Temperatura hoy', 'Temperature today'), '<b class="pk-v"></b>')}<canvas class="pk-chart" width="640" height="170"></canvas><div class="pk-sub pk-th-s"></div>`,
(card, w) => {
    if (loading(card, w, '.pk-th-s')) return;
    const x = wx(w), hs = nextHours(x, 24), c = card.querySelector('canvas'), g = c.getContext('2d'), W = c.width, H = c.height;
    const t = hs.map(h => h.temp), mn = Math.min(...t), mx = Math.max(...t);
    card.querySelector('.pk-v').textContent = `${Math.round(x.now.t)}°`;
    card.querySelector('.pk-th-s').textContent = `${tr(w, 'Mín', 'Low')} ${Math.round(mn)}° ${tr(w, 'a las', 'at')} ${new Date(hs[t.indexOf(mn)].t).getHours()}h · ${tr(w, 'Máx', 'High')} ${Math.round(mx)}° ${tr(w, 'a las', 'at')} ${new Date(hs[t.indexOf(mx)].t).getHours()}h`;
    g.clearRect(0, 0, W, H);
    const px = i => 20 + i * (W - 40) / (t.length - 1), py = v => H - 34 - (v - mn) / Math.max(1, mx - mn) * (H - 60);
    const grad = g.createLinearGradient(0, 0, W, 0); grad.addColorStop(0, '#7cc4ff'); grad.addColorStop(0.5, '#ffd166'); grad.addColorStop(1, '#ff8a5c');
    g.beginPath(); t.forEach((v, i) => (i ? g.lineTo(px(i), py(v)) : g.moveTo(px(i), py(v)))); g.strokeStyle = grad; g.lineWidth = 4; g.lineJoin = 'round'; g.stroke();
    g.fillStyle = 'rgba(255,255,255,0.8)'; g.font = '600 20px Segoe UI'; g.textAlign = 'center';
    t.forEach((v, i) => { if (i % 4 === 0) { g.fillText(`${Math.round(v)}°`, px(i), py(v) - 12); g.fillStyle = 'rgba(255,255,255,0.5)'; g.fillText(`${new Date(hs[i].t).getHours()}h`, px(i), H - 6); g.fillStyle = 'rgba(255,255,255,0.8)'; } });
});

const UV_LEVELS = [[3, 'Bajo', 'Low', '#4ade80'], [6, 'Moderado', 'Moderate', '#facc15'], [8, 'Alto', 'High', '#fb923c'], [11, 'Muy alto', 'Very high', '#ef4444'], [99, 'Extremo', 'Extreme', '#a855f7']];
def('uv', 280, w => `${head(tr(w, 'Índice UV', 'UV index'), '<span class="pk-sub pk-city"></span>')}<div class="pk-flex"><b class="pk-big pk-uv-v"></b><div><div class="pk-mid pk-uv-l"></div><div class="pk-sub pk-uv-max"></div></div></div><div class="pk-uv-scale"><i class="pk-uv-mark"></i></div><div class="pk-sub pk-uv-tip"></div>`,
(card, w) => {
    if (loading(card, w, '.pk-uv-tip')) return;
    const x = wx(w), uv = x.now.uv ?? 0, lv = UV_LEVELS.find(l => uv < l[0]);
    card.querySelector('.pk-city').textContent = city(w);
    card.querySelector('.pk-uv-v').textContent = Math.round(uv);
    card.querySelector('.pk-uv-l').textContent = isEn(w) ? lv[2] : lv[1];
    card.querySelector('.pk-uv-l').style.color = lv[3];
    card.querySelector('.pk-uv-max').textContent = `${tr(w, 'Máximo hoy', 'Max today')}: ${Math.round(x.days[0].uv ?? 0)}`;
    card.querySelector('.pk-uv-mark').style.left = `${clamp(uv / 11, 0, 1) * 100}%`;
    card.querySelector('.pk-uv-tip').textContent = uv < 3 ? tr(w, 'No necesitas protección.', 'No protection needed.') : uv < 6 ? tr(w, 'Gafas y protector si sales a mediodía.', 'Sunglasses and sunscreen at noon.') : tr(w, 'Protector, gorra y busca sombra.', 'Sunscreen, hat and shade.');
});

const AQ = {};
async function airFetch(x, key) {
    const a = (AQ[key] ??= { at: 0 });
    if (Date.now() - a.at < 30 * 60000 || a.busy) return a;
    a.busy = true;
    try {
        const d = await (await fetch(`https://air-quality-api.open-meteo.com/v1/air-quality?latitude=${x.lat}&longitude=${x.lon}&current=european_aqi,pm2_5,pm10`)).json();
        Object.assign(a, { at: Date.now(), aqi: d.current.european_aqi, pm25: d.current.pm2_5, pm10: d.current.pm10, failed: false });
    } catch { a.at = Date.now() - 25 * 60000; a.failed = true; }
    a.busy = false;
    return a;
}
const AQ_LEVELS = [[20, 'Buena', 'Good', '#4ade80'], [40, 'Aceptable', 'Fair', '#a3e635'], [60, 'Moderada', 'Moderate', '#facc15'], [80, 'Mala', 'Poor', '#fb923c'], [100, 'Muy mala', 'Very poor', '#ef4444'], [9999, 'Pésima', 'Extremely poor', '#a855f7']];
def('airquality', 290, w => `${head(tr(w, 'Calidad del aire', 'Air quality'), '<span class="pk-sub pk-city"></span>')}<div class="pk-flex"><b class="pk-big pk-aq-v">—</b><div><div class="pk-mid pk-aq-l"></div><div class="pk-sub pk-aq-pm"></div></div></div><div class="pk-uv-scale pk-aq-scale"><i class="pk-uv-mark"></i></div>`,
(card, w) => {
    const x = wx(w);
    if (!x || !x.lat) { card.querySelector('.pk-aq-l').textContent = tr(w, 'Cargando…', 'Loading…'); return; }
    card.querySelector('.pk-city').textContent = city(w);
    const a = AQ[w.Id]; airFetch(x, w.Id).then(() => {});
    if (!a || a.aqi == null) return;
    const lv = AQ_LEVELS.find(l => a.aqi <= l[0]);
    card.querySelector('.pk-aq-v').textContent = Math.round(a.aqi);
    card.querySelector('.pk-aq-l').textContent = isEn(w) ? lv[2] : lv[1];
    card.querySelector('.pk-aq-l').style.color = lv[3];
    card.querySelector('.pk-aq-pm').textContent = `PM2.5 ${Math.round(a.pm25)} · PM10 ${Math.round(a.pm10)} µg/m³`;
    card.querySelector('.pk-uv-mark').style.left = `${clamp(a.aqi / 100, 0, 1) * 100}%`;
});

def('feelslike', 290, w => `${head(tr(w, 'Sensación térmica', 'Feels like'), '<span class="pk-sub pk-city"></span>')}<div class="pk-flex"><b class="pk-big pk-fl-v"></b><div class="pk-sub pk-fl-real"></div></div>
    <div class="pk-stats"><div><small>${tr(w, 'Humedad', 'Humidity')}</small><b class="pk-fl-h"></b></div><div><small>${tr(w, 'Viento', 'Wind')}</small><b class="pk-fl-w"></b></div><div><small>${tr(w, 'Lluvia', 'Rain')}</small><b class="pk-fl-r"></b></div></div>`,
(card, w) => {
    if (loading(card, w, '.pk-fl-real')) return;
    const x = wx(w);
    card.querySelector('.pk-city').textContent = city(w);
    card.querySelector('.pk-fl-v').textContent = `${Math.round(x.now.feels)}°`;
    const diff = Math.round(x.now.feels - x.now.t);
    card.querySelector('.pk-fl-real').textContent = `${tr(w, 'Real', 'Actual')} ${Math.round(x.now.t)}°${diff ? ` · ${diff > 0 ? tr(w, 'se siente más calor', 'feels warmer') : tr(w, 'se siente más frío', 'feels colder')}` : ''}`;
    card.querySelector('.pk-fl-h').textContent = `${x.now.hum}%`;
    card.querySelector('.pk-fl-w').textContent = `${Math.round(x.now.wind)} km/h`;
    card.querySelector('.pk-fl-r').textContent = `${x.days[0].pop ?? 0}%`;
});

const BEAUFORT = [[1, 'Calma', 'Calm'], [6, 'Brisa muy leve', 'Light air'], [12, 'Brisa leve', 'Light breeze'], [20, 'Brisa suave', 'Gentle breeze'], [29, 'Brisa moderada', 'Moderate breeze'], [39, 'Brisa fresca', 'Fresh breeze'], [50, 'Viento fuerte', 'Strong breeze'], [62, 'Viento muy fuerte', 'Near gale'], [999, 'Temporal', 'Gale']];
const DIRS_ES = ['N', 'NE', 'E', 'SE', 'S', 'SO', 'O', 'NO'], DIRS_EN = ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'];
def('wind', 260, w => `${head(tr(w, 'Viento', 'Wind'), '<span class="pk-sub pk-city"></span>')}
    <svg class="pk-compass" viewBox="0 0 140 140"><circle cx="70" cy="70" r="60" class="pk-cp-ring"/>${[...Array(36)].map((_, i) => `<line x1="70" y1="12" x2="70" y2="${i % 9 ? 17 : 22}" transform="rotate(${i * 10} 70 70)" class="pk-cp-tick"/>`).join('')}
    <text x="70" y="36" class="pk-cp-n">N</text><text x="70" y="114" class="pk-cp-l">S</text><text x="108" y="74" class="pk-cp-l">E</text><text x="32" y="74" class="pk-cp-l">${tr(w, 'O', 'W')}</text>
    <g class="pk-cp-arrow"><path d="M70 30 L78 72 L70 66 L62 72 Z"/><path d="M70 110 L74 76 L66 76 Z" class="tail"/></g></svg>
    <div class="pk-mid pk-wd-v"></div><div class="pk-sub pk-wd-b"></div>`,
(card, w) => {
    if (loading(card, w, '.pk-wd-b')) return;
    const x = wx(w), sp = x.now.wind, dir = x.now.dir ?? 0;
    card.querySelector('.pk-city').textContent = city(w);
    // Arrow points where the wind goes (it comes from `dir`).
    card.querySelector('.pk-cp-arrow').setAttribute('transform', `rotate(${(dir + 180) % 360} 70 70)`);
    card.querySelector('.pk-wd-v').textContent = `${Math.round(sp)} km/h ${tr(w, 'del', 'from')} ${(isEn(w) ? DIRS_EN : DIRS_ES)[Math.round(dir / 45) % 8]}`;
    const b = BEAUFORT.find(b => sp < b[0]);
    card.querySelector('.pk-wd-b').textContent = isEn(w) ? b[2] : b[1];
});

def('weatherhero', 340, w => `<div class="pk-hero"><div class="pk-hero-top"><div><div class="pk-hero-city"></div><div class="pk-hero-desc"></div></div><span class="pk-hero-ico"></span></div>
    <div class="pk-hero-temp"></div><div class="pk-hero-mm"></div></div>`,
(card, w) => {
    const x = wx(w);
    card.querySelector('.pk-hero-city').textContent = city(w);
    if (!x || !x.now) { card.querySelector('.pk-hero-desc').textContent = x && x.failed ? tr(w, 'Sin datos del clima', 'No weather data') : tr(w, 'Cargando…', 'Loading…'); return; }
    const c = x.now.code;
    const kind = c <= 1 ? 'clear' : c <= 3 ? 'cloud' : c <= 48 ? 'fog' : c <= 67 || (c >= 80 && c <= 82) ? 'rain' : c <= 77 || c === 85 || c === 86 ? 'snow' : 'storm';
    card.dataset.sky = (x.now.day ? 'day-' : 'night-') + kind;
    card.querySelector('.pk-hero-desc').textContent = wxText(w, c);
    card.querySelector('.pk-hero-ico').innerHTML = wxIcon(c);
    card.querySelector('.pk-hero-temp').textContent = `${Math.round(x.now.t)}°`;
    card.querySelector('.pk-hero-mm').textContent = `${tr(w, 'Máx', 'H')} ${x.days[0].max}° · ${tr(w, 'Mín', 'L')} ${x.days[0].min}° · ${tr(w, 'Sensación', 'Feels')} ${Math.round(x.now.feels)}°`;
});

def('weekbars', 320, w => `${head(tr(w, 'Próximos 7 días', 'Next 7 days'), '<span class="pk-sub pk-city"></span>')}<div class="pk-wk"></div>`,
(card, w) => {
    const x = wx(w);
    if (!x || !x.days || !x.days.length) return;
    card.querySelector('.pk-city').textContent = city(w);
    const box = card.querySelector('.pk-wk'), key = JSON.stringify(x.days);
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    const lo = Math.min(...x.days.map(d => d.min)), hi = Math.max(...x.days.map(d => d.max)), span = Math.max(1, hi - lo);
    box.innerHTML = x.days.map((d, i) => `<div class="pk-wk-r"><span class="pk-wk-d">${i ? cap(new Date(d.date + 'T12:00').toLocaleDateString(lang(w), { weekday: 'short' }).replace('.', '')) : tr(w, 'Hoy', 'Today')}</span>
        <span class="pk-wk-i">${wxIcon(d.code)}</span><small class="pk-wk-p">${d.pop >= 30 ? d.pop + '%' : ''}</small><span class="pk-wk-mn">${d.min}°</span>
        <span class="pk-wk-bar"><i style="left:${(d.min - lo) / span * 100}%;right:${(hi - d.max) / span * 100}%"></i></span><span class="pk-wk-mx">${d.max}°</span></div>`).join('');
});

def('goldenhour', 300, w => `${head(tr(w, 'Hora dorada', 'Golden hour'), '<span class="pk-sub pk-city"></span>')}<div class="pk-gh"></div><div class="pk-sub pk-gh-next"></div>`,
(card, w, now) => {
    if (loading(card, w, '.pk-gh-next')) return;
    const x = wx(w), rise = new Date(x.days[0].rise), set = new Date(x.days[0].set), m = 60000;
    const slots = [[tr(w, 'Hora azul', 'Blue hour'), new Date(rise - 30 * m), rise, 'blue'], [tr(w, 'Dorada mañana', 'Golden AM'), rise, new Date(+rise + 60 * m), 'gold'], [tr(w, 'Dorada tarde', 'Golden PM'), new Date(set - 60 * m), set, 'gold'], [tr(w, 'Hora azul', 'Blue hour'), set, new Date(+set + 30 * m), 'blue']];
    card.querySelector('.pk-city').textContent = city(w);
    card.querySelector('.pk-gh').innerHTML = slots.map(([n, a, b, c]) => `<div class="pk-gh-s ${c}${now >= a && now <= b ? ' now' : ''}"><small>${n}</small><b>${hm(w, a)}–${hm(w, b)}</b></div>`).join('');
    const next = slots.find(s => s[2] > now);
    card.querySelector('.pk-gh-next').textContent = next ? (now >= next[1] ? tr(w, `¡Ahora! ${next[0]} hasta las ${hm(w, next[2])}`, `Now! ${next[0]} until ${hm(w, next[2])}`) : tr(w, `Próxima: ${next[0].toLowerCase()} en ${dur(w, (next[1] - now) / 1000)}`, `Next: ${next[0].toLowerCase()} in ${dur(w, (next[1] - now) / 1000)}`)) : tr(w, 'Mañana más luz bonita.', 'More nice light tomorrow.');
});

def('seasons', 300, w => `${head(tr(w, 'Estación', 'Season'))}<div class="pk-big pk-ss-n"></div><div class="pk-bar"><i></i></div><div class="pk-sub pk-ss-s"></div>`,
(card, w, now) => {
    const x = wx(w), south = x && x.lat < 0, y = now.getFullYear();
    // Astronomical seasons (approximate dates); the tropics still go by these names.
    const marks = [[new Date(y - 1, 11, 21), 0], [new Date(y, 2, 20), 1], [new Date(y, 5, 21), 2], [new Date(y, 8, 22), 3], [new Date(y, 11, 21), 0], [new Date(y + 1, 2, 20), 1]];
    let i = 0; while (marks[i + 1][0] <= now) i++;
    const names = isEn(w) ? ['Winter', 'Spring', 'Summer', 'Autumn'] : ['Invierno', 'Primavera', 'Verano', 'Otoño'];
    const s = (marks[i][1] + (south ? 2 : 0)) % 4, nx = (marks[i + 1][1] + (south ? 2 : 0)) % 4;
    card.dataset.season = s;
    card.querySelector('.pk-ss-n').textContent = names[s];
    card.querySelector('.pk-bar i').style.width = `${(now - marks[i][0]) / (marks[i + 1][0] - marks[i][0]) * 100}%`;
    card.querySelector('.pk-ss-s').textContent = tr(w, `${names[nx]} en ${Math.ceil((marks[i + 1][0] - now) / 86400000)} días`, `${names[nx]} in ${Math.ceil((marks[i + 1][0] - now) / 86400000)} days`);
});

def('umbrella', 280, w => `<div class="pk-title">${tr(w, '¿Llevo paraguas hoy?', 'Umbrella today?')}</div><div class="pk-um"><span class="pk-um-i">${ICONS.umbrella}</span><b class="pk-um-a">…</b></div><div class="pk-sub pk-um-s"></div>`,
(card, w) => {
    const x = wx(w);
    if (!x || !x.now) return;
    const today = dayKey(), hs = x.hours.filter(h => h.t.startsWith(today) && new Date(h.t).getHours() >= new Date().getHours());
    const max = Math.max(0, ...hs.map(h => h.pop)), wet = hs.filter(h => h.pop >= 40).map(h => new Date(h.t).getHours());
    const yes = max >= 40;
    card.dataset.answer = yes ? 'yes' : 'no';
    card.querySelector('.pk-um-a').textContent = yes ? tr(w, 'Sí', 'Yes') : 'No';
    card.querySelector('.pk-um-s').textContent = yes ? tr(w, `Hasta ${max}% de lluvia, sobre todo a las ${wet.slice(0, 3).map(h => h + 'h').join(', ')}`, `Up to ${max}% rain, mostly at ${wet.slice(0, 3).map(h => h + 'h').join(', ')}`) : tr(w, `Como mucho ${max}% de lluvia en lo que queda del día`, `At most ${max}% rain for the rest of the day`);
});

// ================= Clocks and calendar =================
const H24 = (w, d) => { let h = d.getHours(); if (w.Is24Hour === false) h = h % 12 || 12; return pad(h); };

// Flip clock: each digit card flips when it changes.
def('flipclock', 330, w => `<div class="pk-flip">${[0, 1, 'c', 2, 3].map(i => i === 'c' ? '<span class="pk-flip-c">:</span>' : `<div class="pk-flip-d" data-i="${i}"><span class="top"></span><span class="bot"></span><span class="flap"></span></div>`).join('')}</div><div class="pk-sub pk-flip-date"></div>`,
(card, w, now) => {
    const digits = (H24(w, now) + pad(now.getMinutes())).split('');
    card.querySelectorAll('.pk-flip-d').forEach((d, i) => {
        const v = digits[i];
        if (d.dataset.v === v) return;
        const old = d.dataset.v ?? v;
        d.dataset.v = v;
        d.querySelector('.top').textContent = v; d.querySelector('.bot').textContent = v;
        const flap = d.querySelector('.flap'); flap.textContent = old;
        d.classList.remove('flipping'); void d.offsetWidth; d.classList.add('flipping');
    });
    card.querySelector('.pk-flip-date').textContent = cap(now.toLocaleDateString(lang(w), { weekday: 'long', day: 'numeric', month: 'long' }));
});

def('binaryclock', 260, w => `<div class="pk-bin">${[2, 4, 3, 4, 3, 4].map((n, c) => `<div class="pk-bin-c">${[8, 4, 2, 1].map(b => `<i data-c="${c}" data-b="${b}" class="${b >= 1 << n ? 'none' : ''}"></i>`).join('')}</div>`).join('')}</div><div class="pk-bin-t"></div>`,
(card, w, now) => {
    const s = H24(w, now) + pad(now.getMinutes()) + pad(now.getSeconds());
    card.querySelectorAll('.pk-bin i').forEach(i => i.classList.toggle('on', (+s[+i.dataset.c] & +i.dataset.b) !== 0));
    card.querySelector('.pk-bin-t').textContent = `${s.slice(0, 2)}:${s.slice(2, 4)}:${s.slice(4)}`;
});

// Word clock in Spanish: the words that say the time (rounded to five minutes) light up.
const WG = [['ES', 'A', 'SON', 'R', 'LA', 'LAS', 'P'], ['UNA', 'DOS', 'TRES', 'N'], ['CUATRO', 'CINCO', 'K'], ['SEIS', 'SIETE', 'M', 'L'], ['OCHO', 'NUEVE', 'T', 'X'], ['DIEZ', 'ONCE', 'DOCE'], ['Y', 'F', 'MENOS', 'Q', 'U', 'E', 'J'], ['CINCO@', 'DIEZ@', 'G', 'B'], ['CUARTO', 'VEINTE', 'O'], ['VEINTICINCO', 'H'], ['MEDIA', 'EN', 'PUNTO', 'Z']];
const WG_HOURS = ['DOCE', 'UNA', 'DOS', 'TRES', 'CUATRO', 'CINCO', 'SEIS', 'SIETE', 'OCHO', 'NUEVE', 'DIEZ', 'ONCE'];
def('wordgrid', 330, () => `<div class="pk-wg">${WG.map(r => `<div>${r.map(word => word.length === 1 && !['Y'].includes(word) ? `<span class="f">${word}</span>` : `<span data-w="${word}">${word.replace('@', '')}</span>`).join('')}</div>`).join('')}</div>`,
(card, w, now) => {
    let m = Math.round(now.getMinutes() / 5) * 5, h = now.getHours();
    if (m === 60) { m = 0; h++; }
    let words = [];
    const minus = m > 30;
    if (minus) h++;
    const hour = WG_HOURS[h % 12], one = hour === 'UNA';
    words.push(one ? 'ES' : 'SON', one ? 'LA' : 'LAS', hour);
    const mm = minus ? 60 - m : m;
    if (mm) words.push(minus ? 'MENOS' : 'Y', { 5: 'CINCO@', 10: 'DIEZ@', 15: 'CUARTO', 20: 'VEINTE', 25: 'VEINTICINCO', 30: 'MEDIA' }[mm]);
    else words.push('EN', 'PUNTO');
    card.querySelectorAll('[data-w]').forEach(s => s.classList.toggle('on', words.includes(s.dataset.w)));
});

def('romanclock', 260, () => `<svg class="pk-roman" viewBox="0 0 200 200"><circle cx="100" cy="100" r="94" class="pk-rm-rim"/><circle cx="100" cy="100" r="86" class="pk-rm-face"/>
    ${['XII', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI'].map((n, i) => { const a = i * Math.PI / 6; return `<text x="${100 + Math.sin(a) * 68}" y="${100 - Math.cos(a) * 68 + 6}" class="pk-rm-n">${n}</text>`; }).join('')}
    ${[...Array(60)].map((_, i) => `<line x1="100" y1="17" x2="100" y2="${i % 5 ? 20 : 23}" transform="rotate(${i * 6} 100 100)" class="pk-rm-t"/>`).join('')}
    <path data-r="h" d="M100 104 L97 100 L100 52 L103 100 Z" class="pk-rm-h"/><path data-r="m" d="M100 108 L98 100 L100 26 L102 100 Z" class="pk-rm-m"/><line data-r="s" x1="100" y1="116" x2="100" y2="24" class="pk-rm-s"/><circle cx="100" cy="100" r="4" class="pk-rm-hub"/></svg>`,
(card, w, now) => {
    const s = now.getSeconds(), m = now.getMinutes() + s / 60, h = now.getHours() % 12 + m / 60;
    card.querySelectorAll('[data-r]').forEach(n => n.setAttribute('transform', `rotate(${n.dataset.r === 'h' ? h * 30 : n.dataset.r === 'm' ? m * 6 : s * 6} 100 100)`));
});

// 24-hour dial: the day (sunrise to sunset, from the weather when there is) and where we are in it.
def('daynight24', 260, w => `<svg class="pk-24" viewBox="0 0 200 200"><circle cx="100" cy="100" r="90" class="pk-24-night"/><path class="pk-24-day"/>
    ${[...Array(24)].map((_, i) => { const a = (i / 24) * 2 * Math.PI; return `<text x="${100 - Math.sin(a) * 76}" y="${100 + Math.cos(a) * 76 + 4}" class="pk-24-n${i % 6 ? ' minor' : ''}">${i}</text>`; }).join('')}
    <line x1="100" y1="100" x2="100" y2="22" class="pk-24-hand"/><circle class="pk-24-sun" r="7"/><circle cx="100" cy="100" r="30" class="pk-24-c"/><text x="100" y="106" class="pk-24-t"></text></svg>`,
(card, w, now) => {
    const x = wx(w), d = x && x.days && x.days[0];
    const frac = t => (t.getHours() + t.getMinutes() / 60) / 24;
    const r0 = d ? frac(new Date(d.rise)) : 0.25, r1 = d ? frac(new Date(d.set)) : 0.75;
    // Midnight at the bottom, noon at the top; hours run clockwise.
    const pt = f => { const a = f * 2 * Math.PI; return [100 - Math.sin(a) * 90, 100 + Math.cos(a) * 90]; };
    const [ax, ay] = pt(r0), [bx, by] = pt(r1);
    card.querySelector('.pk-24-day').setAttribute('d', `M100 100 L${ax} ${ay} A90 90 0 ${r1 - r0 > 0.5 ? 1 : 0} 1 ${bx} ${by} Z`);
    const f = frac(now), [sx, sy] = pt(f), [hx, hy] = [100 - Math.sin(f * 2 * Math.PI) * 62, 100 + Math.cos(f * 2 * Math.PI) * 62];
    const hand = card.querySelector('.pk-24-hand'); hand.setAttribute('x2', hx); hand.setAttribute('y2', hy);
    const sun = card.querySelector('.pk-24-sun'); sun.setAttribute('cx', sx); sun.setAttribute('cy', sy); sun.classList.toggle('moon', f < r0 || f > r1);
    card.querySelector('.pk-24-t').textContent = `${pad(now.getHours())}:${pad(now.getMinutes())}`;
});

// LCD with seven-segment digits (the unlit segments show faintly).
const SEG = { 0: 'abcdef', 1: 'bc', 2: 'abdeg', 3: 'abcdg', 4: 'bcfg', 5: 'acdfg', 6: 'acdefg', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
const segSvg = () => `<svg viewBox="0 0 60 100" class="pk-seg"><path data-s="a" d="M12 6 L48 6 L42 13 L18 13Z"/><path data-s="b" d="M50 9 L50 47 L44 43 L44 15Z"/><path data-s="c" d="M50 53 L50 91 L44 85 L44 57Z"/><path data-s="d" d="M12 94 L48 94 L42 87 L18 87Z"/><path data-s="e" d="M10 53 L10 91 L16 85 L16 57Z"/><path data-s="f" d="M10 9 L10 47 L16 43 L16 15Z"/><path data-s="g" d="M13 50 L19 46 L41 46 L47 50 L41 54 L19 54Z"/></svg>`;
def('lcdclock', 330, w => `<div class="pk-lcd"><div class="pk-lcd-top"><span class="pk-lcd-day"></span><span class="pk-lcd-ampm"></span></div><div class="pk-lcd-digits">${segSvg()}${segSvg()}<span class="pk-lcd-colon">:</span>${segSvg()}${segSvg()}<span class="pk-lcd-sec"></span></div><div class="pk-lcd-date"></div></div>`,
(card, w, now) => {
    const d = (H24(w, now) + pad(now.getMinutes())).split('');
    card.querySelectorAll('.pk-seg').forEach((svg, i) => svg.querySelectorAll('path').forEach(p => p.classList.toggle('on', SEG[d[i]].includes(p.dataset.s))));
    card.querySelector('.pk-lcd-sec').textContent = pad(now.getSeconds());
    card.querySelector('.pk-lcd-colon').classList.toggle('dim', now.getSeconds() % 2 === 1);
    card.querySelector('.pk-lcd-day').textContent = now.toLocaleDateString(lang(w), { weekday: 'short' }).replace('.', '').toUpperCase();
    card.querySelector('.pk-lcd-ampm').textContent = w.Is24Hour === false ? (now.getHours() < 12 ? 'AM' : 'PM') : '24H';
    card.querySelector('.pk-lcd-date').textContent = `${pad(now.getDate())}.${pad(now.getMonth() + 1)}.${now.getFullYear()}`;
});

def('nixie', 360, w => `<div class="pk-nixie">${[0, 1, 'c', 2, 3, 'c', 4, 5].map(i => i === 'c' ? '<span class="pk-nx-dot"><i></i><i></i></span>' : `<div class="pk-nx-tube" data-i="${i}">${[...'0123456789'].map(n => `<b data-n="${n}">${n}</b>`).join('')}</div>`).join('')}</div>`,
(card, w, now) => {
    const s = H24(w, now) + pad(now.getMinutes()) + pad(now.getSeconds());
    card.querySelectorAll('.pk-nx-tube').forEach(t => t.querySelectorAll('b').forEach(b => b.classList.toggle('on', b.dataset.n === s[+t.dataset.i])));
});

def('neonclock', 330, w => `<div class="pk-neon"><div class="pk-neon-t"></div><div class="pk-neon-d"></div></div>`,
(card, w, now) => {
    card.querySelector('.pk-neon-t').textContent = hm(w, now);
    card.querySelector('.pk-neon-d').textContent = now.toLocaleDateString(lang(w), { weekday: 'long' });
});

// Tear-off calendar: the page of the day.
def('tearoff', 210, w => `<div class="pk-tear"><div class="pk-tear-m"></div><div class="pk-tear-n"></div><div class="pk-tear-w"></div><div class="pk-tear-f"></div></div>`,
(card, w, now) => {
    card.querySelector('.pk-tear-m').textContent = `${now.toLocaleDateString(lang(w), { month: 'long' })} ${now.getFullYear()}`;
    card.querySelector('.pk-tear-n').textContent = now.getDate();
    card.querySelector('.pk-tear-w').textContent = now.toLocaleDateString(lang(w), { weekday: 'long' });
    const doy = Math.floor((now - new Date(now.getFullYear(), 0, 0)) / 86400000), len = (new Date(now.getFullYear() + 1, 0, 1) - new Date(now.getFullYear(), 0, 1)) / 86400000;
    card.querySelector('.pk-tear-f').textContent = tr(w, `Día ${doy} · faltan ${len - doy}`, `Day ${doy} · ${len - doy} left`);
    card.classList.toggle('pk-sun-day', now.getDay() === 0);
});

def('yearmini', 420, w => `${head('', '')}<div class="pk-ym"></div>`,
(card, w, now) => {
    const box = card.querySelector('.pk-ym'), key = now.toDateString();
    card.querySelector('.pk-title').textContent = now.getFullYear();
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    const wd = isEn(w) ? WEEK_EN : WEEK_ES;
    box.innerHTML = [...Array(12)].map((_, m) => {
        const first = new Date(now.getFullYear(), m, 1), days = new Date(now.getFullYear(), m + 1, 0).getDate(), start = (first.getDay() + 6) % 7;
        let cells = wd.map(d => `<i class="h">${d}</i>`).join('') + '<i></i>'.repeat(start);
        for (let d = 1; d <= days; d++) cells += `<i class="${m === now.getMonth() && d === now.getDate() ? 'today' : (m < now.getMonth() || (m === now.getMonth() && d < now.getDate())) ? 'past' : ''}">${d}</i>`;
        return `<div class="pk-ym-m${m === now.getMonth() ? ' cur' : ''}"><b>${first.toLocaleDateString(lang(w), { month: 'short' }).replace('.', '')}</b><div class="pk-ym-g">${cells}</div></div>`;
    }).join('');
});

const isoWeek = d => { const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate())); const day = t.getUTCDay() || 7; t.setUTCDate(t.getUTCDate() + 4 - day); const y0 = new Date(Date.UTC(t.getUTCFullYear(), 0, 1)); return Math.ceil(((t - y0) / 86400000 + 1) / 7); };
def('weeknum', 260, w => `<div class="pk-sub pk-caps">${tr(w, 'Semana', 'Week')}</div><div class="pk-big pk-wn"></div><div class="pk-stats"><div><small>${tr(w, 'Día del año', 'Day of year')}</small><b class="pk-wn-d"></b></div><div><small>${tr(w, 'Trimestre', 'Quarter')}</small><b class="pk-wn-q"></b></div></div><div class="pk-wn-days"></div>`,
(card, w, now) => {
    const doy = Math.floor((now - new Date(now.getFullYear(), 0, 0)) / 86400000);
    card.querySelector('.pk-wn').textContent = isoWeek(now);
    card.querySelector('.pk-wn-d').textContent = doy;
    card.querySelector('.pk-wn-q').textContent = `T${Math.floor(now.getMonth() / 3) + 1}`;
    const wd = (now.getDay() + 6) % 7;
    card.querySelector('.pk-wn-days').innerHTML = (isEn(w) ? WEEK_EN : WEEK_ES).map((d, i) => `<i class="${i < wd ? 'past' : i === wd ? 'today' : ''}">${d}</i>`).join('');
});

def('yeardots', 380, w => `${head('', '<span class="pk-sub pk-yd-s"></span>')}<div class="pk-yd"></div>`,
(card, w, now) => {
    const y = now.getFullYear(), len = (new Date(y + 1, 0, 1) - new Date(y, 0, 1)) / 86400000, doy = Math.floor((now - new Date(y, 0, 0)) / 86400000);
    card.querySelector('.pk-title').textContent = `${y} · ${Math.round(doy / len * 100)}%`;
    card.querySelector('.pk-yd-s').textContent = tr(w, `Quedan ${len - doy} días`, `${len - doy} days left`);
    const box = card.querySelector('.pk-yd');
    if (box.dataset.v === String(doy)) return;
    box.dataset.v = doy;
    box.innerHTML = [...Array(len)].map((_, i) => `<i class="${i + 1 < doy ? 'past' : i + 1 === doy ? 'today' : ''}"></i>`).join('');
});

// Time zones: your day and two other cities side by side, with their working hours, to find a time for a call.
const ZONES = [['America/Bogota', 'Bogotá'], ['America/Mexico_City', 'Ciudad de México'], ['America/New_York', 'Nueva York'], ['America/Los_Angeles', 'Los Ángeles'], ['America/Argentina/Buenos_Aires', 'Buenos Aires'], ['America/Santiago', 'Santiago'], ['Europe/Madrid', 'Madrid'], ['Europe/London', 'Londres'], ['Asia/Tokyo', 'Tokio'], ['Australia/Sydney', 'Sídney']];
def('tzplanner', 420, w => `${head(tr(w, 'Husos horarios', 'Time zones'), `<span class="pk-sub">${tr(w, 'Toca una ciudad para cambiarla', 'Tap a city to change it')}</span>`)}<div class="pk-tz"></div>`,
(card, w, now) => {
    const sel = load(w, 'z', [2, 6]);
    const rows = [['local', tr(w, 'Aquí', 'Here')], ...sel.map(i => ZONES[i % ZONES.length])];
    const here = zoneParts(now, 'local');
    card.querySelector('.pk-tz').innerHTML = rows.map(([tz, name], r) => {
        const z = zoneParts(now, tz), off = Math.round(((z.day - here.day) / 60000 + z.mins - here.mins) / 60);
        const cells = [...Array(24)].map((_, i) => { const h = ((here.h - 4 + i) % 24 + 24 + off) % 24; return `<i class="${h >= 9 && h < 18 ? 'work' : h >= 22 || h < 7 ? 'sleep' : ''}${i === 4 ? ' now' : ''}">${h}</i>`; }).join('');
        return `<div class="pk-tz-r"><button class="pk-tz-n" ${r ? `data-pk="zone" data-r="${r - 1}"` : ''}><b>${name}</b><small>${pad(z.h)}:${pad(z.m)}${r ? ` · ${off >= 0 ? '+' : ''}${off} h` : ''}</small></button><div class="pk-tz-h">${cells}</div></div>`;
    }).join('');
}, { act: { zone: (card, w, b) => { const s = load(w, 'z', [2, 6]); s[+b.dataset.r] = (s[+b.dataset.r] + 1) % ZONES.length; save(w, 'z', s); } } });

// Is it Friday yet?
def('weekend', 260, w => `<div class="pk-title">${tr(w, '¿Ya es viernes?', 'Is it Friday yet?')}</div><div class="pk-huge pk-fr-a"></div><div class="pk-sub pk-fr-s"></div><div class="pk-bar"><i></i></div>`,
(card, w, now) => {
    const d = now.getDay(), fri = new Date(now); fri.setDate(now.getDate() + ((5 - d + 7) % 7)); fri.setHours(18, 0, 0, 0);
    const weekend = d === 6 || d === 0 || (d === 5 && now.getHours() >= 18);
    card.dataset.answer = d === 5 || weekend ? 'yes' : 'no';
    card.querySelector('.pk-fr-a').textContent = d === 5 || weekend ? tr(w, '¡SÍ!', 'YES!') : 'NO';
    const mon = mondayOf(now);
    card.querySelector('.pk-bar i').style.width = `${clamp((now - mon) / (fri - mon), 0, 1) * 100}%`;
    card.querySelector('.pk-fr-s').textContent = weekend ? tr(w, 'Disfruta el fin de semana', 'Enjoy the weekend') : tr(w, `Faltan ${dur(w, (fri - now) / 1000)} para el finde`, `${dur(w, (fri - now) / 1000)} to the weekend`);
});

// Birthdays: who is next and in how many days.
def('birthdays', 300, w => `${head(tr(w, 'Cumpleaños', 'Birthdays'), gl('E787'))}<div class="pk-list pk-bd"></div>
    <div class="pk-row2"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Nombre', 'Name')}"><input class="pk-in pk-date-in" type="date"></div>`,
(card, w, now) => {
    const people = list(w, 'p', [{ n: 'Ana', d: '1990-02-14' }, { n: tr(w, 'Papá', 'Dad'), d: '1962-07-03' }, { n: 'Luis', d: '1995-11-28' }]);
    const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
    const next = people.map((p, i) => { const b = new Date(p.d + 'T00:00'); const on = new Date(now.getFullYear(), b.getMonth(), b.getDate()); if (on < today) on.setFullYear(on.getFullYear() + 1); return { name: p.n, i, on, days: Math.round((on - today) / 86400000), age: on.getFullYear() - b.getFullYear() }; }).sort((a, b) => a.days - b.days);
    const box = card.querySelector('.pk-bd'), key = JSON.stringify(next.map(x => [x.name, x.days]));
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = next.slice(0, 5).map(x => `<div class="pk-row${x.days === 0 ? ' due' : ''}"><span class="pk-bd-day"><b>${x.on.getDate()}</b><small>${x.on.toLocaleDateString(lang(w), { month: 'short' }).replace('.', '')}</small></span><span class="pk-grow">${esc(x.name)}<small class="pk-sub"> · ${tr(w, 'cumple', 'turns')} ${x.age}</small></span><b class="pk-at">${x.days === 0 ? tr(w, '¡Hoy!', 'Today!') : x.days === 1 ? tr(w, 'Mañana', 'Tomorrow') : `${x.days} ${tr(w, 'días', 'days')}`}</b><button class="pk-x" data-pk="del" data-i="${x.i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        add: (card, w, t) => { const d = card.querySelector('.pk-date-in').value; if (!t.value.trim() || !d) return; const p = list(w, 'p', []); p.push({ n: t.value.trim(), d }); save(w, 'p', p); t.value = ''; },
        del: (card, w, b) => { const p = list(w, 'p', []); p.splice(+b.dataset.i, 1); save(w, 'p', p); },
    }
});

// Alarm: rings (and flashes) at the time you set, until you stop it. Only while Velvet Desktop is running.
const ringing = {};
def('alarm', 270, w => `${head(tr(w, 'Alarma', 'Alarm'), `<button class="pk-switch" data-pk="onoff"><i></i></button>`)}
    <input class="pk-ghost pk-alarm-t" type="time" data-pk-change="time"><input class="pk-ghost" data-pk-input="label" placeholder="${tr(w, 'Etiqueta', 'Label')}">
    <div class="pk-sub pk-al-s"></div><button class="pk-btn pk-main pk-al-stop" data-pk="stop">${tr(w, 'Detener', 'Stop')}</button>`,
(card, w, now) => {
    const st = load(w, 'st', { t: '07:00', on: false, label: tr(w, 'Despertar', 'Wake up'), last: '' });
    const ti = card.querySelector('.pk-alarm-t'), li = card.querySelector('[data-pk-input="label"]');
    if (document.activeElement !== ti) ti.value = st.t;
    if (document.activeElement !== li) li.value = st.label;
    card.querySelector('.pk-switch').classList.toggle('on', st.on);
    const [h, m] = st.t.split(':').map(Number); let at = new Date(now); at.setHours(h, m, 0, 0); if (at <= now) at.setDate(at.getDate() + 1);
    if (st.on && `${pad(now.getHours())}:${pad(now.getMinutes())}` === st.t && st.last !== dayKey(now)) { st.last = dayKey(now); save(w, 'st', st); ringing[w.Id] = true; }
    if (ringing[w.Id]) { flash(card); beep(880, 0.25, 3, 0.3, 0.35); }
    card.classList.toggle('pk-ringing', !!ringing[w.Id]);
    card.querySelector('.pk-al-s').textContent = ringing[w.Id] ? st.label : st.on ? tr(w, `Sonará en ${dur(w, (at - now) / 1000)}`, `Rings in ${dur(w, (at - now) / 1000)}`) : tr(w, 'Apagada', 'Off');
}, {
    act: {
        onoff: (card, w) => { const s = load(w, 'st', { t: '07:00', on: false, label: '', last: '' }); s.on = !s.on; save(w, 'st', s); if (s.on) audio(); },
        time: (card, w, t) => { const s = load(w, 'st', { t: '07:00', on: true, label: '', last: '' }); s.t = t.value || s.t; s.last = ''; save(w, 'st', s); },
        label: (card, w, t) => { const s = load(w, 'st', { t: '07:00', on: false, label: '', last: '' }); s.label = t.value; save(w, 'st', s); },
        stop: (card, w) => { ringing[w.Id] = false; },
    }
});

// My exact age, ticking.
def('agecounter', 300, w => `${head(tr(w, 'Mi edad', 'My age'), `<input class="pk-ghost pk-date-sm" type="date" data-pk-change="born">`)}<div class="pk-age"></div><div class="pk-sub pk-age-s"></div>`,
(card, w, now) => {
    const born = load(w, 'born', '2000-01-01'), bi = card.querySelector('.pk-date-sm');
    if (document.activeElement !== bi) bi.value = born;
    const b = new Date(born + 'T00:00'); let nb = new Date(now.getFullYear(), b.getMonth(), b.getDate()); if (nb < now) nb.setFullYear(nb.getFullYear() + 1);
    const days = Math.ceil((nb - now) / 86400000);
    card.querySelector('.pk-age-s').textContent = days >= 365 ? tr(w, '¡Feliz cumpleaños!', 'Happy birthday!') : tr(w, `Tu cumpleaños en ${days} días · ${Math.floor((now - b) / 86400000).toLocaleString('es-ES')} días vividos`, `Birthday in ${days} days · ${Math.floor((now - b) / 86400000).toLocaleString('en-US')} days lived`);
    PK.agecounter.fast(card, w);
}, {
    fast: (card, w) => {
        const b = new Date(load(w, 'born', '2000-01-01') + 'T00:00'), yrs = (Date.now() - b) / (365.2425 * 86400000);
        const [i, f] = yrs.toFixed(9).split('.');
        card.querySelector('.pk-age').innerHTML = `${i}<small>.${f}</small>`;
    },
    act: { born: (card, w, t) => { if (t.value) save(w, 'born', t.value); } }
});

// Streak: days without (or with) something, and the best streak.
def('streak', 270, w => `<input class="pk-ghost pk-title-in" data-pk-input="name"><div class="pk-huge pk-sk-n"></div><div class="pk-sub pk-sk-s"></div><div class="pk-btns"><button class="pk-btn" data-pk="reset">${tr(w, 'Reiniciar racha', 'Reset streak')}</button></div>`,
(card, w, now) => {
    const st = load(w, 'st', null) || (() => { const d = new Date(now); d.setDate(d.getDate() - 12); const s = { name: tr(w, 'Días sin azúcar', 'Days without sugar'), from: dayKey(d), best: 21 }; save(w, 'st', s); return s; })();
    const nm = card.querySelector('.pk-title-in');
    if (document.activeElement !== nm) nm.value = st.name;
    const n = Math.floor((new Date(dayKey(now) + 'T00:00') - new Date(st.from + 'T00:00')) / 86400000);
    card.querySelector('.pk-sk-n').textContent = n;
    card.querySelector('.pk-sk-s').textContent = `${n === 1 ? tr(w, 'día', 'day') : tr(w, 'días', 'days')} · ${tr(w, 'mejor racha', 'best')}: ${Math.max(st.best || 0, n)}`;
}, {
    act: {
        name: (card, w, t) => { const s = load(w, 'st', {}); s.name = t.value; save(w, 'st', s); },
        reset: (card, w) => { const s = load(w, 'st', {}); const n = Math.floor((new Date(dayKey() + 'T00:00') - new Date(s.from + 'T00:00')) / 86400000); s.best = Math.max(s.best || 0, n); s.from = dayKey(); save(w, 'st', s); },
    }
});

// ================= Music (what plays in any app, through Windows' media controls) =================
const mlive = { live: true };
const mediaBtns = () => `<div class="pk-mb"><button class="pk-mbtn" data-pk="prev">${gl('E892')}</button><button class="pk-mbtn pk-play" data-pk="play"></button><button class="pk-mbtn" data-pk="next">${gl('E893')}</button></div>`;
const mediaAct = { prev: () => post({ action: 'media', op: 'prev' }), next: () => post({ action: 'media', op: 'next' }), play: () => post({ action: 'media', op: 'playpause' }) };
function mediaFill(card, w) {
    const m = media();
    card.classList.toggle('pk-playing', !!(m && m.Playing));
    card.querySelectorAll('.pk-m-title').forEach(e => { e.textContent = m && m.Title ? m.Title : tr(w, 'Nada sonando', 'Nothing playing'); });
    card.querySelectorAll('.pk-m-artist').forEach(e => { e.textContent = m && m.Artist ? m.Artist : tr(w, 'Pon música en cualquier app', 'Play music in any app'); });
    card.querySelectorAll('.pk-play').forEach(e => { e.innerHTML = gl(m && m.Playing ? 'E769' : 'E768'); });
    card.querySelectorAll('.pk-m-art').forEach(e => { const u = m && m.Art ? `url("${m.Art}")` : ''; if (e.dataset.u !== u) { e.dataset.u = u; e.style.backgroundImage = u; e.classList.toggle('empty', !u); } });
    card.querySelectorAll('.pk-m-prog').forEach(e => { e.style.width = `${m && m.Duration ? clamp(m.Position / m.Duration, 0, 1) * 100 : 0}%`; });
    card.querySelectorAll('.pk-m-pos').forEach(e => { e.textContent = m && m.Duration ? formatSeconds(m.Position) : '--:--'; });
    card.querySelectorAll('.pk-m-dur').forEach(e => { e.textContent = m && m.Duration ? formatSeconds(m.Duration) : '--:--'; });
    return m;
}

def('coverbig', 300, w => `<div class="pk-cv"><div class="pk-cv-bg pk-m-art"></div><div class="pk-cv-art pk-m-art"></div></div>
    <div class="pk-m-title pk-mid pk-ell"></div><div class="pk-m-artist pk-sub pk-ell"></div>
    <div class="pk-bar"><i class="pk-m-prog"></i></div><div class="pk-times2"><small class="pk-m-pos"></small><small class="pk-m-dur"></small></div>${mediaBtns()}`,
(card, w) => mediaFill(card, w), { ...mlive, act: mediaAct });

def('cassette', 330, w => `<div class="pk-cs"><div class="pk-cs-label"><span class="pk-m-title pk-ell"></span><small class="pk-m-artist pk-ell"></small></div>
    <div class="pk-cs-win"><i class="pk-reel l"></i><i class="pk-tape"></i><i class="pk-reel r"></i></div><div class="pk-cs-bot"></div></div>${mediaBtns()}`,
(card, w) => {
    const m = mediaFill(card, w);
    const p = m && m.Duration ? m.Position / m.Duration : 0.3;
    card.querySelector('.pk-reel.l').style.setProperty('--r', `${30 - p * 12}px`);
    card.querySelector('.pk-reel.r').style.setProperty('--r', `${18 + p * 12}px`);
}, { ...mlive, act: mediaAct });

// Shared spectrum smoothing for the pack visualizers.
let pkBars = new Float32Array(64), pkPeak = 1e-3;
function spectrum() {
    audioFeed(true);
    let mx = 0;
    if (vizData) for (let i = 1; i < 96; i++) mx = Math.max(mx, vizData[i] || 0);
    pkPeak = Math.max(mx, pkPeak * 0.992, 1e-3);
    for (let i = 0; i < 64; i++) {
        const k = 1 + Math.floor(Math.pow(i / 64, 1.6) * 90), v = vizData ? Math.min(1, (vizData[k] || 0) / pkPeak) : 0;
        pkBars[i] += (v - pkBars[i]) * (v > pkBars[i] ? 0.5 : 0.12);
    }
    return pkBars;
}
def('radialviz', 280, w => `<div class="pk-rv"><canvas width="520" height="520"></canvas><div class="pk-rv-art pk-m-art"></div></div><div class="pk-m-title pk-mid pk-ell pk-c"></div><div class="pk-m-artist pk-sub pk-ell pk-c"></div>`,
(card, w) => mediaFill(card, w), {
    ...mlive, fast: card => {
        const b = spectrum(), c = card.querySelector('canvas'), g = c.getContext('2d'), W = c.width, cx = W / 2, r0 = W * 0.27;
        g.clearRect(0, 0, W, W);
        const col = getComputedStyle(card).getPropertyValue('--pk-acc') || '#8ad8ff';
        g.lineCap = 'round'; g.lineWidth = 7;
        for (let i = 0; i < 128; i++) {
            const v = b[i < 64 ? i : 127 - i], a = i / 128 * Math.PI * 2 - Math.PI / 2, len = 8 + v * W * 0.2;
            g.strokeStyle = col.trim(); g.globalAlpha = 0.5 + v * 0.5;
            g.beginPath(); g.moveTo(cx + Math.cos(a) * r0, cx + Math.sin(a) * r0); g.lineTo(cx + Math.cos(a) * (r0 + len), cx + Math.sin(a) * (r0 + len)); g.stroke();
        }
        g.globalAlpha = 1;
    }
});

def('waveform', 380, w => `<canvas class="pk-wave" width="720" height="160"></canvas><div class="pk-row"><span class="pk-grow"><span class="pk-m-title pk-mid pk-ell"></span> <span class="pk-m-artist pk-sub"></span></span></div>`,
(card, w) => mediaFill(card, w), {
    ...mlive, fast: (card, w, t) => {
        const b = spectrum(), c = card.querySelector('canvas'), g = c.getContext('2d'), W = c.width, H = c.height;
        g.clearRect(0, 0, W, H);
        const col = (getComputedStyle(card).getPropertyValue('--pk-acc') || '#8ad8ff').trim();
        for (let layer = 0; layer < 3; layer++) {
            g.beginPath();
            for (let x = 0; x <= W; x += 6) {
                const i = Math.floor(x / W * 48), amp = (b[i] * 0.8 + 0.05) * H * 0.42 * (1 - layer * 0.28);
                const y = H / 2 + Math.sin(x * 0.03 + t * 0.004 * (layer + 1) + layer) * amp;
                x ? g.lineTo(x, y) : g.moveTo(x, y);
            }
            g.strokeStyle = col; g.globalAlpha = 1 - layer * 0.3; g.lineWidth = 3 - layer; g.stroke();
        }
        g.globalAlpha = 1;
    }
});

def('mediapill', 340, w => `<div class="pk-pill"><div class="pk-m-art pk-pill-art"></div><div class="pk-pill-t"><div class="pk-m-title pk-ell"></div><div class="pk-m-artist pk-sub pk-ell"></div></div>${mediaBtns()}</div>`,
(card, w) => mediaFill(card, w), { ...mlive, act: mediaAct });

def('musicring', 240, w => `<div class="pk-mr">${ring(96, 'pk-mr-ring')}<div class="pk-mr-art pk-m-art"></div><button class="pk-mr-play pk-play" data-pk="play"></button></div><div class="pk-m-title pk-mid pk-ell pk-c"></div><div class="pk-m-artist pk-sub pk-ell pk-c"></div>`,
(card, w) => { const m = mediaFill(card, w); setRing(card.querySelector('.pk-mr-ring'), m && m.Duration ? m.Position / m.Duration : 0); }, { ...mlive, act: mediaAct });

def('marquee', 460, w => `<div class="pk-mq"><span class="pk-mq-ico">${gl('E8D6')}</span><div class="pk-mq-win"><div class="pk-mq-text"></div></div></div>`,
(card, w) => {
    const m = media(), txt = m && m.Title ? `${m.Title} — ${m.Artist || ''}` : tr(w, 'Nada sonando ahora mismo', 'Nothing playing right now');
    const el = card.querySelector('.pk-mq-text');
    if (el.dataset.v !== txt) { el.dataset.v = txt; el.textContent = `${txt}     ·     ${txt}     ·     `; }
    card.classList.toggle('pk-playing', !!(m && m.Playing));
}, mlive);

// Online radio (SomaFM, listener-supported, free streams) with its own volume.
const STATIONS = [['Groove Salad', 'groovesalad', 'Ambient · downtempo'], ['Lush', 'lush', 'Voces suaves'], ['Drone Zone', 'dronezone', 'Ambient espacial'], ['Secret Agent', 'secretagent', 'Lounge · jazz'], ['Indie Pop Rocks!', 'indiepop', 'Indie pop'], ['Beat Blender', 'beatblender', 'Deep house']];
let radio = null, radioOn = -1;
def('radio', 320, w => `${head(tr(w, 'Radio online', 'Online radio'), '<span class="pk-sub">SomaFM</span>')}<div class="pk-list pk-st">${STATIONS.map(([n, , g], i) => `<button class="pk-st-r" data-pk="st" data-i="${i}"><span class="pk-st-p">${gl('E768')}</span><span class="pk-grow"><b>${n}</b><small>${g}</small></span><span class="pk-eq"><i></i><i></i><i></i></span></button>`).join('')}</div>
    <div class="pk-row">${gl('E767')}<input type="range" class="pk-range" min="0" max="100" data-pk-input="vol"></div>`,
(card, w) => {
    card.querySelector('.pk-range').value = load(w, 'vol', 60);
    card.querySelectorAll('.pk-st-r').forEach(r => { const on = +r.dataset.i === radioOn; r.classList.toggle('on', on); r.querySelector('.pk-st-p').innerHTML = gl(on ? 'E71A' : 'E768'); });
}, {
    act: {
        st: (card, w, b) => {
            const i = +b.dataset.i;
            if (radioOn === i) { radio?.pause(); radioOn = -1; return; }
            radio ??= new Audio();
            radio.src = `https://ice1.somafm.com/${STATIONS[i][1]}-128-mp3`;
            radio.volume = load(w, 'vol', 60) / 100;
            radio.play().catch(() => { radioOn = -1; });
            radioOn = i;
        },
        vol: (card, w, t) => { save(w, 'vol', +t.value); if (radio) radio.volume = +t.value / 100; },
    }
});

// Ambient sounds made live (rain, white / brown noise, waves, wind, fire): nothing is downloaded.
const AMB = {};
function noiseBuffer(a, kind) {
    const len = a.sampleRate * 4, buf = a.createBuffer(1, len, a.sampleRate), d = buf.getChannelData(0);
    let last = 0, b0 = 0, b1 = 0, b2 = 0;
    for (let i = 0; i < len; i++) {
        const white = Math.random() * 2 - 1;
        if (kind === 'brown') { last = (last + 0.02 * white) / 1.02; d[i] = last * 3.5; }
        else if (kind === 'pink') { b0 = 0.99765 * b0 + white * 0.099; b1 = 0.963 * b1 + white * 0.2965; b2 = 0.57 * b2 + white * 1.0526; d[i] = (b0 + b1 + b2 + white * 0.1848) * 0.12; }
        else d[i] = white * 0.35;
    }
    return buf;
}
const AMB_KINDS = [['rain', 'Lluvia', 'Rain', 'pink', 1800, 0], ['white', 'Ruido blanco', 'White noise', 'white', 0, 0], ['brown', 'Ruido marrón', 'Brown noise', 'brown', 0, 0], ['waves', 'Olas', 'Waves', 'brown', 900, 0.09], ['wind', 'Viento', 'Wind', 'pink', 500, 0.05], ['fire', 'Chimenea', 'Fireplace', 'brown', 300, 0]];
def('ambient', 320, w => `${head(tr(w, 'Sonidos para concentrarte', 'Focus sounds'))}<div class="pk-amb">${AMB_KINDS.map(([k, es, en]) => `<button class="pk-amb-b" data-pk="snd" data-k="${k}"><span>${ICONS[k]}</span><small>${isEn(w) ? en : es}</small></button>`).join('')}</div>
    <div class="pk-row">${gl('E767')}<input type="range" class="pk-range" min="0" max="100" data-pk-input="vol"></div>`,
(card, w) => {
    card.querySelector('.pk-range').value = load(w, 'vol', 50);
    card.querySelectorAll('.pk-amb-b').forEach(b => b.classList.toggle('on', !!AMB[b.dataset.k]));
}, {
    act: {
        snd: (card, w, b) => {
            const k = b.dataset.k, a = audio();
            if (AMB[k]) { AMB[k].stop(); delete AMB[k]; return; }
            const [, , , kind, filt, lfo] = AMB_KINDS.find(x => x[0] === k);
            const src = a.createBufferSource(); src.buffer = noiseBuffer(a, kind); src.loop = true;
            const gain = a.createGain(); gain.gain.value = load(w, 'vol', 50) / 100;
            let node = src;
            if (filt) { const f = a.createBiquadFilter(); f.type = k === 'fire' ? 'lowpass' : 'bandpass'; f.frequency.value = filt; f.Q.value = 0.6; node.connect(f); node = f; }
            const g2 = a.createGain(); node.connect(g2); g2.connect(gain); gain.connect(a.destination);
            const extra = [];
            if (lfo) { const o = a.createOscillator(), og = a.createGain(); o.frequency.value = lfo; og.gain.value = 0.45; g2.gain.value = 0.55; o.connect(og).connect(g2.gain); o.start(); extra.push(o); }
            if (k === 'fire') {
                // Crackles: short random clicks over the low rumble.
                const t = setInterval(() => { if (Math.random() < 0.5) beep(1800 + Math.random() * 2400, 0.02, 1, 0, 0.05 * gain.gain.value); }, 180);
                extra.push({ stop: () => clearInterval(t) });
            }
            src.start();
            AMB[k] = { gain, stop: () => { try { src.stop(); } catch { } extra.forEach(e => e.stop()); } };
        },
        vol: (card, w, t) => { save(w, 'vol', +t.value); Object.values(AMB).forEach(s => s.gain.gain.value = +t.value / 100); },
    }
});

// Metronome: tempo, tap tempo and the beat (the first of each bar is higher).
const metro = {};
def('metronome', 290, w => `${head(tr(w, 'Metrónomo', 'Metronome'), '<span class="pk-sub pk-mt-sig">4/4</span>')}<div class="pk-mt-beats"><i></i><i></i><i></i><i></i></div>
    <div class="pk-flex pk-center"><button class="pk-btn" data-pk="dn">−</button><div class="pk-big pk-mt-bpm"></div><button class="pk-btn" data-pk="up">+</button></div><div class="pk-sub pk-c">BPM</div>
    <div class="pk-btns"><button class="pk-btn pk-main" data-pk="go"></button><button class="pk-btn" data-pk="tap">Tap</button></div>`,
(card, w) => {
    const m = (metro[w.Id] ??= { bpm: load(w, 'bpm', 100), on: false, beat: -1, taps: [] });
    card.querySelector('.pk-mt-bpm').textContent = m.bpm;
    card.querySelector('[data-pk="go"]').innerHTML = gl(m.on ? 'E71A' : 'E768');
}, {
    act: {
        up: (card, w) => setBpm(w, metro[w.Id].bpm + 2), dn: (card, w) => setBpm(w, metro[w.Id].bpm - 2),
        tap: (card, w) => { const m = metro[w.Id], t = performance.now(); m.taps = m.taps.filter(x => t - x < 3000); m.taps.push(t); if (m.taps.length >= 3) setBpm(w, Math.round(60000 / ((m.taps[m.taps.length - 1] - m.taps[0]) / (m.taps.length - 1)))); },
        go: (card, w) => {
            const m = metro[w.Id];
            if (m.on) { clearInterval(m.timer); m.on = false; card.querySelectorAll('.pk-mt-beats i').forEach(i => i.className = ''); return; }
            m.on = true; m.beat = -1;
            const tick = () => { m.beat = (m.beat + 1) % 4; beep(m.beat ? 1000 : 1500, 0.05, 1, 0, 0.4); card.querySelectorAll('.pk-mt-beats i').forEach((i, n) => i.className = n === m.beat ? (n ? 'on' : 'on first') : ''); };
            tick(); m.timer = setInterval(tick, 60000 / m.bpm);
        },
    }
});
function setBpm(w, v) { const m = metro[w.Id]; m.bpm = clamp(v, 30, 240); save(w, 'bpm', m.bpm); if (m.on) { clearInterval(m.timer); m.on = false; const card = document.querySelector(`[id="widget-${w.Id}"] .pk`); if (card) PK.metronome.act.go(card, w); } }

// ================= Health =================
const glass = full => `<svg viewBox="0 0 24 32" class="pk-glass${full ? ' full' : ''}"><path d="M3 3 L21 3 L19 29 L5 29 Z" class="g"/><path d="M4.2 12 L19.8 12 L18.9 28 L5.1 28 Z" class="w"/></svg>`;
def('water', 300, w => `${head(tr(w, 'Agua de hoy', 'Water today'), '<b class="pk-wt-l"></b>')}<div class="pk-wt"></div><div class="pk-sub pk-wt-s"></div>`,
(card, w, now) => {
    const n = load(w, 'd:' + dayKey(now), 0), goal = 8;
    card.querySelector('.pk-wt').innerHTML = [...Array(goal)].map((_, i) => `<button class="pk-wt-g" data-pk="set" data-n="${i + 1}">${glass(i < n)}</button>`).join('');
    card.querySelector('.pk-wt-l').textContent = `${(n * 0.25).toLocaleString(lang(w))} / 2 L`;
    card.querySelector('.pk-wt-s').textContent = n >= goal ? tr(w, '¡Meta cumplida!', 'Goal reached!') : tr(w, `Te faltan ${goal - n} vasos. Toca uno al beberlo.`, `${goal - n} glasses to go. Tap one when you drink.`);
}, { act: { set: (card, w, b) => { const k = 'd:' + dayKey(), n = +b.dataset.n; save(w, k, load(w, k, 0) === n ? n - 1 : n); } } });

// Guided breathing: the circle grows when you breathe in, holds and shrinks when you breathe out.
const BREATH = [[['4-7-8', '4-7-8'], [[4, 'in'], [7, 'hold'], [8, 'out']]], [['Caja', 'Box'], [[4, 'in'], [4, 'hold'], [4, 'out'], [4, 'hold2']]], [['Calma', 'Calm'], [[5, 'in'], [5, 'out']]]];
const breath = {};
def('breathe', 280, w => `${head(tr(w, 'Respira', 'Breathe'), `<span class="pk-chips pk-chips-sm">${BREATH.map(([n], i) => `<button class="pk-chip" data-pk="mode" data-i="${i}">${tr(w, n[0], n[1])}</button>`).join('')}</span>`)}
    <div class="pk-br"><i class="pk-br-c"></i><span class="pk-br-t"></span></div><div class="pk-btns"><button class="pk-btn pk-main" data-pk="go"></button></div>`,
(card, w) => {
    const b = (breath[w.Id] ??= { mode: 0, start: 0 });
    card.querySelectorAll('.pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.i === b.mode));
    card.querySelector('[data-pk="go"]').textContent = b.start ? tr(w, 'Parar', 'Stop') : tr(w, 'Empezar', 'Start');
    if (!b.start) { card.querySelector('.pk-br-t').textContent = tr(w, 'Listo cuando quieras', 'Ready when you are'); card.querySelector('.pk-br-c').style.transform = 'scale(0.55)'; }
}, {
    fast: (card, w) => {
        const b = breath[w.Id]; if (!b || !b.start) return;
        const steps = BREATH[b.mode][1], total = steps.reduce((a, s) => a + s[0], 0);
        let t = ((performance.now() - b.start) / 1000) % total, i = 0;
        while (t > steps[i][0]) { t -= steps[i][0]; i++; }
        const [len, kind] = steps[i], p = t / len, ease = 0.5 - Math.cos(p * Math.PI) / 2;
        const sc = kind === 'in' ? 0.55 + 0.45 * ease : kind === 'out' ? 1 - 0.45 * ease : kind === 'hold' ? 1 : 0.55;
        card.querySelector('.pk-br-c').style.transform = `scale(${sc})`;
        const words = { in: tr(w, 'Inhala', 'Breathe in'), out: tr(w, 'Exhala', 'Breathe out'), hold: tr(w, 'Mantén', 'Hold'), hold2: tr(w, 'Mantén', 'Hold') };
        card.querySelector('.pk-br-t').textContent = `${words[kind]} · ${Math.ceil(len - t)}`;
    },
    act: { mode: (card, w, b) => { breath[w.Id].mode = +b.dataset.i; }, go: (card, w) => { const b = breath[w.Id]; b.start = b.start ? 0 : performance.now(); } }
});

// 20-20-20: every 20 minutes, look 6 metres away for 20 seconds.
const eye = {};
def('eyerest', 280, w => `${head(tr(w, 'Descanso visual', 'Eye break'), `<button class="pk-switch" data-pk="onoff"><i></i></button>`)}<div class="pk-big pk-ey-t"></div><div class="pk-sub pk-ey-s"></div>`,
(card, w) => {
    const on = load(w, 'on', true), e = (eye[w.Id] ??= { next: Date.now() + 20 * 60000, rest: 0 });
    card.querySelector('.pk-switch').classList.toggle('on', on);
    const now = Date.now();
    if (on && !e.rest && now >= e.next) { e.rest = now + 20000; flash(card); beep(660, 0.15, 2); }
    if (e.rest && now >= e.rest) { e.rest = 0; e.next = now + 20 * 60000; beep(990, 0.1, 1); }
    card.classList.toggle('pk-soon', !!e.rest);
    card.querySelector('.pk-ey-t').textContent = !on ? '—' : e.rest ? `${Math.ceil((e.rest - now) / 1000)} s` : mmss((e.next - now) / 1000);
    card.querySelector('.pk-ey-s').textContent = !on ? tr(w, 'Apagado', 'Off') : e.rest ? tr(w, 'Mira algo lejano (a unos 6 m) y parpadea', 'Look at something far away and blink') : tr(w, 'para tu próxima pausa de 20 segundos', 'until your next 20-second break');
}, { act: { onoff: (card, w) => { save(w, 'on', !load(w, 'on', true)); eye[w.Id] = { next: Date.now() + 20 * 60000, rest: 0 }; audio(); } } });

// Active breaks: stand up and stretch every so often; one stretch suggested each time.
const STRETCH_ES = ['Rota los hombros 10 veces hacia atrás', 'Estira el cuello hacia cada lado, 15 s', 'Ponte de pie y estira los brazos arriba', 'Camina un minuto y toma agua', 'Abre y cierra las manos 15 veces', 'Gira la cadera en círculos, 10 por lado'];
const STRETCH_EN = ['Roll your shoulders back 10 times', 'Stretch your neck to each side, 15 s', 'Stand up and reach up high', 'Walk for a minute and drink water', 'Open and close your hands 15 times', 'Circle your hips, 10 each way'];
def('activebreak', 300, w => `${head(tr(w, 'Pausas activas', 'Active breaks'), `<span class="pk-chips pk-chips-sm">${[30, 45, 60].map(m => `<button class="pk-chip" data-pk="every" data-m="${m}">${m}'</button>`).join('')}</span>`)}
    <div class="pk-mid pk-ab-t"></div><div class="pk-ab-tip"></div><div class="pk-btns"><button class="pk-btn pk-main" data-pk="done">${tr(w, 'Hecho', 'Done')}</button><span class="pk-sub pk-ab-n"></span></div>`,
(card, w, now) => {
    const every = load(w, 'every', 60), st = load(w, 'st', { next: +now + every * 60000, tip: 0 });
    card.querySelectorAll('.pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.m === every));
    const due = now >= st.next;
    if (due && !card.classList.contains('pk-soon')) { flash(card); beep(740, 0.15, 2); }
    card.classList.toggle('pk-soon', due);
    card.querySelector('.pk-ab-t').textContent = due ? tr(w, '¡Hora de moverte!', 'Time to move!') : tr(w, `Próxima pausa en ${mmss((st.next - now) / 1000)}`, `Next break in ${mmss((st.next - now) / 1000)}`);
    card.querySelector('.pk-ab-tip').textContent = (isEn(w) ? STRETCH_EN : STRETCH_ES)[st.tip % STRETCH_ES.length];
    card.querySelector('.pk-ab-n').textContent = tr(w, `${load(w, 'n:' + dayKey(now), 0)} hoy`, `${load(w, 'n:' + dayKey(now), 0)} today`);
}, {
    act: {
        every: (card, w, b) => { save(w, 'every', +b.dataset.m); save(w, 'st', { next: Date.now() + +b.dataset.m * 60000, tip: load(w, 'st', { tip: 0 }).tip }); },
        done: (card, w) => { const k = 'n:' + dayKey(); save(w, k, load(w, k, 0) + 1); const st = load(w, 'st', { tip: 0 }); save(w, 'st', { next: Date.now() + load(w, 'every', 60) * 60000, tip: (st.tip || 0) + 1 }); },
    }
});

// Sleep: when to wake up if you sleep now, and when to go to bed to wake up at a set time (90-minute cycles).
def('sleepcalc', 320, w => `${head(tr(w, 'Sueño', 'Sleep'), gl('E708'))}<div class="pk-sub">${tr(w, 'Si te duermes ahora, despierta a las:', 'If you sleep now, wake up at:')}</div><div class="pk-sl-a"></div>
    <div class="pk-row"><span class="pk-sub pk-grow">${tr(w, 'Para despertar a las', 'To wake up at')}</span><input class="pk-ghost pk-time" type="time" data-pk-change="wake"></div><div class="pk-sl-b"></div>`,
(card, w, now) => {
    const wake = load(w, 'wake', '06:30'), wi = card.querySelector('.pk-time');
    if (document.activeElement !== wi) wi.value = wake;
    const add = (d, m) => new Date(+d + m * 60000);
    const asleep = add(now, 15);
    card.querySelector('.pk-sl-a').innerHTML = [4, 5, 6].map(c => `<span class="pk-sl-t${c === 5 ? ' best' : ''}"><b>${hm(w, add(asleep, c * 90))}</b><small>${c} ${tr(w, 'ciclos', 'cycles')}</small></span>`).join('');
    const [h, m] = wake.split(':').map(Number); const wk = new Date(now); wk.setHours(h, m, 0, 0); if (wk < now) wk.setDate(wk.getDate() + 1);
    card.querySelector('.pk-sl-b').innerHTML = `<span class="pk-sub">${tr(w, 'acuéstate a las', 'go to bed at')}</span> ` + [6, 5].map(c => `<b class="pk-sl-bed">${hm(w, add(wk, -c * 90 - 15))}</b>`).join(` <span class="pk-sub">${tr(w, 'o', 'or')}</span> `);
}, { act: { wake: (card, w, t) => { if (t.value) save(w, 'wake', t.value); } } });

// Mood: one tap a day; the week as coloured dots.
const face = (i) => `<svg viewBox="0 0 40 40" class="pk-face f${i}"><circle cx="20" cy="20" r="18"/><circle cx="14" cy="16" r="2.2" class="e"/><circle cx="26" cy="16" r="2.2" class="e"/><path class="m" d="${['M12 29 Q20 21 28 29', 'M12 28 Q20 24 28 28', 'M12 26 L28 26', 'M12 24 Q20 30 28 24', 'M11 23 Q20 34 29 23'][i]}"/></svg>`;
def('mood', 320, w => `${head(tr(w, '¿Cómo te sientes hoy?', 'How do you feel today?'))}<div class="pk-md">${[0, 1, 2, 3, 4].map(i => `<button class="pk-md-b" data-pk="set" data-i="${i}">${face(i)}</button>`).join('')}</div><div class="pk-md-week"></div>`,
(card, w, now) => {
    const log = load(w, 'log', {}), today = log[dayKey(now)];
    card.querySelectorAll('.pk-md-b').forEach(b => b.classList.toggle('on', +b.dataset.i === today));
    const mon = mondayOf(now), wk = isEn(w) ? WEEK_EN : WEEK_ES;
    card.querySelector('.pk-md-week').innerHTML = wk.map((d, i) => { const day = new Date(mon); day.setDate(mon.getDate() + i); const v = log[dayKey(day)]; return `<span><i class="${v == null ? '' : 'f' + v}"></i><small>${d}</small></span>`; }).join('');
}, { act: { set: (card, w, b) => { const log = load(w, 'log', {}); log[dayKey()] = +b.dataset.i; save(w, 'log', log); } } });

def('meds', 300, w => `${head(tr(w, 'Medicinas de hoy', "Today's meds"), '<b class="pk-count"></b>')}<div class="pk-list pk-md-list"></div>
    <div class="pk-row2"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Medicina o vitamina', 'Medicine or vitamin')}"><input class="pk-in pk-time-in" type="time" value="08:00"></div>`,
(card, w, now) => {
    const meds = list(w, 'm', [{ n: tr(w, 'Vitamina D', 'Vitamin D'), at: '08:00' }, { n: 'Omega 3', at: '14:00' }]).sort((a, b) => a.at.localeCompare(b.at));
    const taken = load(w, 't:' + dayKey(now), []), nowHm = `${pad(now.getHours())}:${pad(now.getMinutes())}`;
    card.querySelector('.pk-count').textContent = `${taken.length}/${meds.length}`;
    const box = card.querySelector('.pk-md-list'), key = JSON.stringify([meds, taken, nowHm.slice(0, 4)]);
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = meds.map((m, i) => `<div class="pk-row${taken.includes(m.n + m.at) ? ' done' : m.at <= nowHm ? ' due' : ''}"><button class="pk-check" data-pk="take" data-k="${esc(m.n + m.at)}"></button><b class="pk-at">${m.at}</b><span class="pk-grow">${esc(m.n)}</span><button class="pk-x" data-pk="del" data-i="${i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        take: (card, w, b) => { const k = 't:' + dayKey(), t = load(w, k, []), id = b.dataset.k; save(w, k, t.includes(id) ? t.filter(x => x !== id) : [...t, id]); },
        add: (card, w, t) => { if (!t.value.trim()) return; const m = list(w, 'm', []); m.push({ n: t.value.trim(), at: card.querySelector('.pk-time-in').value || '08:00' }); save(w, 'm', m); t.value = ''; },
        del: (card, w, b) => { const m = list(w, 'm', []).sort((a, b) => a.at.localeCompare(b.at)); m.splice(+b.dataset.i, 1); save(w, 'm', m); },
    }
});

const FAST_PLANS = [[16, 8], [18, 6], [14, 10]];
def('fasting', 290, w => `${head(tr(w, 'Ayuno', 'Fasting'), `<span class="pk-chips pk-chips-sm">${FAST_PLANS.map(([a, b], i) => `<button class="pk-chip" data-pk="plan" data-i="${i}">${a}:${b}</button>`).join('')}</span>`)}
    <div class="pk-flex">${ring(40, 'pk-ring-big')}<div><div class="pk-mid pk-fs-state"></div><div class="pk-big pk-fs-t"></div><div class="pk-sub pk-fs-s"></div></div></div><div class="pk-btns"><button class="pk-btn pk-main" data-pk="go"></button></div>`,
(card, w, now) => {
    const st = load(w, 'st', { plan: 0, start: 0 }), [fh] = FAST_PLANS[st.plan];
    card.querySelectorAll('.pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.i === st.plan));
    const on = !!st.start, el = on ? (now - st.start) / 1000 : 0, goal = fh * 3600;
    setRing(card.querySelector('.pk-ring'), on ? el / goal : 0);
    card.classList.toggle('pk-done', on && el >= goal);
    card.querySelector('.pk-fs-state').textContent = !on ? tr(w, 'Ventana de comida', 'Eating window') : el >= goal ? tr(w, '¡Meta lograda!', 'Goal reached!') : tr(w, 'Ayunando', 'Fasting');
    card.querySelector('.pk-fs-t').textContent = on ? mmss(el) : `${fh} h`;
    card.querySelector('.pk-fs-s').textContent = on ? (el < goal ? tr(w, `Faltan ${dur(w, goal - el)}`, `${dur(w, goal - el)} to go`) : tr(w, 'Puedes comer cuando quieras', 'You can eat now')) : tr(w, 'Pulsa empezar tras tu última comida', 'Press start after your last meal');
    card.querySelector('[data-pk="go"]').textContent = on ? tr(w, 'Terminar ayuno', 'End fast') : tr(w, 'Empezar ayuno', 'Start fast');
}, {
    act: {
        plan: (card, w, b) => { const s = load(w, 'st', { plan: 0, start: 0 }); s.plan = +b.dataset.i; save(w, 'st', s); },
        go: (card, w) => { const s = load(w, 'st', { plan: 0, start: 0 }); s.start = s.start ? 0 : Date.now(); save(w, 'st', s); },
    }
});

// ================= Money (reference prices only, not financial advice) =================
const FX = { at: 0, rates: null, busy: false };
async function fxRates() {
    if (FX.busy || (FX.rates && Date.now() - FX.at < 6 * 3600000)) return FX.rates;
    const cached = JSON.parse(localStorage.getItem('pk:fx') || 'null');
    if (cached && Date.now() - cached.at < 6 * 3600000) { Object.assign(FX, cached); return FX.rates; }
    FX.busy = true;
    try { const d = await (await fetch('https://open.er-api.com/v6/latest/USD')).json(); if (d && d.rates) { FX.rates = d.rates; FX.at = Date.now(); localStorage.setItem('pk:fx', JSON.stringify({ at: FX.at, rates: FX.rates })); } }
    catch { }
    FX.busy = false;
    return FX.rates;
}
const CURS = ['USD', 'EUR', 'COP', 'MXN', 'ARS', 'CLP', 'PEN', 'BRL', 'GBP', 'JPY'];
const conv = (v, from, to) => FX.rates ? v / FX.rates[from] * FX.rates[to] : NaN;
def('rates', 300, w => `${head(tr(w, 'Divisas', 'Currencies'), `<button class="pk-chip on" data-pk="base"></button>`)}<div class="pk-list pk-fx"></div><div class="pk-sub pk-fx-s"></div>`,
(card, w) => {
    fxRates();
    const base = load(w, 'base', 'USD');
    card.querySelector('[data-pk="base"]').textContent = `1 ${base}`;
    if (!FX.rates) { card.querySelector('.pk-fx-s').textContent = tr(w, 'Cargando cambios…', 'Loading rates…'); return; }
    card.querySelector('.pk-fx').innerHTML = CURS.filter(c => c !== base).slice(0, 6).map(c => `<div class="pk-row"><span class="pk-fx-c">${c}</span><span class="pk-grow pk-r"><b>${num(conv(1, base, c), conv(1, base, c) < 10 ? 4 : 2)}</b></span></div>`).join('');
    card.querySelector('.pk-fx-s').textContent = `${tr(w, 'Actualizado', 'Updated')} ${hm(w, new Date(FX.at))} · ${tr(w, 'solo referencia', 'reference only')}`;
}, { act: { base: (card, w) => { const b = load(w, 'base', 'USD'); save(w, 'base', CURS[(CURS.indexOf(b) + 1) % CURS.length]); } } });

def('converter', 300, w => `${head(tr(w, 'Conversor de moneda', 'Currency converter'))}
    <div class="pk-cvt"><input class="pk-in pk-cvt-v" type="number" data-pk-input="amt"><button class="pk-chip on" data-pk="from"></button></div>
    <button class="pk-x pk-swap" data-pk="swap">${gl('E8AB')}</button>
    <div class="pk-cvt"><b class="pk-big pk-cvt-r"></b><button class="pk-chip on" data-pk="to"></button></div><div class="pk-sub pk-cvt-s"></div>`,
(card, w) => {
    fxRates();
    const st = load(w, 'st', { amt: 100, from: 'USD', to: 'COP' }), vi = card.querySelector('.pk-cvt-v');
    if (document.activeElement !== vi) vi.value = st.amt;
    card.querySelector('[data-pk="from"]').textContent = st.from;
    card.querySelector('[data-pk="to"]').textContent = st.to;
    const r = conv(+vi.value || 0, st.from, st.to);
    card.querySelector('.pk-cvt-r').textContent = isNaN(r) ? '…' : num(r, r < 100 ? 2 : 0);
    card.querySelector('.pk-cvt-s').textContent = isNaN(r) ? tr(w, 'Cargando cambios…', 'Loading rates…') : `1 ${st.from} = ${num(conv(1, st.from, st.to), 4)} ${st.to}`;
}, {
    act: {
        amt: (card, w, t) => { const s = load(w, 'st', { amt: 100, from: 'USD', to: 'COP' }); s.amt = +t.value || 0; save(w, 'st', s); refresh(card); },
        from: (card, w) => { const s = load(w, 'st', { amt: 100, from: 'USD', to: 'COP' }); s.from = CURS[(CURS.indexOf(s.from) + 1) % CURS.length]; save(w, 'st', s); },
        to: (card, w) => { const s = load(w, 'st', { amt: 100, from: 'USD', to: 'COP' }); s.to = CURS[(CURS.indexOf(s.to) + 1) % CURS.length]; save(w, 'st', s); },
        swap: (card, w) => { const s = load(w, 'st', { amt: 100, from: 'USD', to: 'COP' }); [s.from, s.to] = [s.to, s.from]; save(w, 'st', s); },
    }
});

const CRYPTO = { at: 0, data: null, busy: false };
async function cryptoFetch() {
    if (CRYPTO.busy || Date.now() - CRYPTO.at < 5 * 60000) return;
    CRYPTO.busy = true;
    try { CRYPTO.data = await (await fetch('https://api.coingecko.com/api/v3/simple/price?ids=bitcoin,ethereum,solana,binancecoin&vs_currencies=usd&include_24hr_change=true')).json(); CRYPTO.at = Date.now(); }
    catch { CRYPTO.at = Date.now() - 4 * 60000; }
    CRYPTO.busy = false;
}
def('crypto', 300, w => `${head(tr(w, 'Criptomonedas', 'Crypto'), '<span class="pk-sub">USD</span>')}<div class="pk-list pk-cr"></div><div class="pk-sub pk-cr-s"></div>`,
(card, w) => {
    cryptoFetch();
    const d = CRYPTO.data;
    if (!d) { card.querySelector('.pk-cr-s').textContent = tr(w, 'Cargando precios…', 'Loading prices…'); return; }
    card.querySelector('.pk-cr').innerHTML = [['bitcoin', 'BTC', 'Bitcoin', '#f7931a'], ['ethereum', 'ETH', 'Ethereum', '#7b8cff'], ['solana', 'SOL', 'Solana', '#14f195'], ['binancecoin', 'BNB', 'BNB', '#f3ba2f']].map(([id, s, n, c]) => {
        const x = d[id]; if (!x) return '';
        const ch = x.usd_24h_change || 0;
        return `<div class="pk-row"><span class="pk-cr-i" style="background:${c}">${s[0]}</span><span class="pk-grow"><b>${n}</b> <small class="pk-sub">${s}</small></span><b>${money(x.usd, 'USD')}</b><span class="pk-cr-ch ${ch >= 0 ? 'up' : 'down'}">${ch >= 0 ? '+' : ''}${ch.toFixed(1)}%</span></div>`;
    }).join('');
    card.querySelector('.pk-cr-s').textContent = `${tr(w, 'Cambio en 24 h · solo información, no es consejo de inversión', '24 h change · information only, not investment advice')}`;
});

// Budget of the month: what you can spend and what is left; expenses are added in two fields.
def('budget', 310, w => `${head(tr(w, 'Presupuesto', 'Budget'), `<input class="pk-ghost pk-num" type="number" data-pk-input="total">`)}
    <div class="pk-big pk-bg-left"></div><div class="pk-bar pk-bar-big"><i></i></div><div class="pk-sub pk-bg-s"></div>
    <div class="pk-list pk-bg-list"></div><div class="pk-row2"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Gasto (ej. Mercado)', 'Expense (e.g. Groceries)')}"><input class="pk-in pk-amt" type="number" placeholder="${tr(w, 'Valor', 'Amount')}" data-pk-enter="add"></div>`,
(card, w, now) => {
    const mk = `${now.getFullYear()}-${now.getMonth()}`, total = load(w, 'total', 2000000), ex = load(w, 'e:' + mk, []);
    const ti = card.querySelector('.pk-num'); if (document.activeElement !== ti) ti.value = total;
    const spent = ex.reduce((a, e) => a + e.v, 0), left = total - spent;
    card.classList.toggle('pk-warn', left < 0);
    card.querySelector('.pk-bg-left').textContent = money(left, 'COP');
    card.querySelector('.pk-bar i').style.width = `${clamp(spent / Math.max(1, total), 0, 1) * 100}%`;
    const daysLeft = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate() - now.getDate() + 1;
    card.querySelector('.pk-bg-s').textContent = `${tr(w, 'Gastado', 'Spent')} ${money(spent, 'COP')} · ${left > 0 ? tr(w, `${money(left / daysLeft, 'COP')} al día`, `${money(left / daysLeft, 'COP')} a day`) : tr(w, 'te pasaste', 'over budget')}`;
    card.querySelector('.pk-bg-list').innerHTML = ex.slice(-3).reverse().map((e, i) => `<div class="pk-row"><span class="pk-grow">${esc(e.n)}</span><b>${money(e.v, 'COP')}</b><button class="pk-x" data-pk="del" data-i="${ex.length - 1 - i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        total: (card, w, t) => save(w, 'total', +t.value || 0),
        add: (card, w) => {
            const n = card.querySelector('.pk-row2 .pk-in'), v = card.querySelector('.pk-amt');
            if (!+v.value) { v.focus(); return; }
            const now = new Date(), k = `e:${now.getFullYear()}-${now.getMonth()}`, ex = load(w, k, []);
            ex.push({ n: n.value.trim() || tr(w, 'Gasto', 'Expense'), v: +v.value }); save(w, k, ex); n.value = ''; v.value = '';
        },
        del: (card, w, b) => { const now = new Date(), k = `e:${now.getFullYear()}-${now.getMonth()}`, ex = load(w, k, []); ex.splice(+b.dataset.i, 1); save(w, k, ex); },
    }
});

def('savings', 290, w => `<input class="pk-ghost pk-title-in" data-pk-input="name"><div class="pk-flex">${ring(40, 'pk-ring-big')}<div><div class="pk-big pk-sv-pct"></div><div class="pk-sub pk-sv-s"></div></div></div>
    <div class="pk-row"><span class="pk-sub pk-grow">${tr(w, 'Meta', 'Goal')}</span><input class="pk-ghost pk-num" type="number" data-pk-input="goal"></div>
    <div class="pk-chips">${[-1, 1, 5, 10].map(p => `<button class="pk-chip" data-pk="add" data-p="${p}">${p > 0 ? '+' : '−'}${Math.abs(p)}%</button>`).join('')}</div>`,
(card, w) => {
    const st = list(w, 'st', { name: tr(w, 'Viaje a la playa', 'Beach trip'), goal: 3000000, saved: 1200000 });
    const ni = card.querySelector('.pk-title-in'), gi = card.querySelector('.pk-num');
    if (document.activeElement !== ni) ni.value = st.name;
    if (document.activeElement !== gi) gi.value = st.goal;
    const p = st.goal ? st.saved / st.goal : 0;
    setRing(card.querySelector('.pk-ring'), p);
    card.querySelector('.pk-sv-pct').textContent = `${Math.round(p * 100)}%`;
    card.querySelector('.pk-sv-s').textContent = `${money(st.saved, 'COP')} ${tr(w, 'de', 'of')} ${money(st.goal, 'COP')}`;
}, {
    act: {
        name: (card, w, t) => { const s = load(w, 'st', {}); s.name = t.value; save(w, 'st', s); },
        goal: (card, w, t) => { const s = load(w, 'st', {}); s.goal = +t.value || 0; save(w, 'st', s); },
        add: (card, w, b) => { const s = load(w, 'st', { goal: 3000000, saved: 0 }); s.saved = clamp(s.saved + s.goal * +b.dataset.p / 100, 0, s.goal * 2); save(w, 'st', s); },
    }
});

def('subs', 310, w => `${head(tr(w, 'Suscripciones', 'Subscriptions'), '<b class="pk-sb-total"></b>')}<div class="pk-list pk-sb-list"></div>
    <div class="pk-row2"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Servicio', 'Service')}"><input class="pk-in pk-amt" type="number" placeholder="${tr(w, 'Precio', 'Price')}"><input class="pk-in pk-day" type="number" min="1" max="31" placeholder="${tr(w, 'Día', 'Day')}"></div>`,
(card, w, now) => {
    const subs = list(w, 's', [{ n: 'Netflix', v: 38900, d: 5 }, { n: 'Spotify', v: 26900, d: 12 }, { n: tr(w, 'Nube 100 GB', 'Cloud 100 GB'), v: 8900, d: 20 }]);
    const nextIn = d => { const t = new Date(now.getFullYear(), now.getMonth(), d); if (t < new Date(now.getFullYear(), now.getMonth(), now.getDate())) t.setMonth(t.getMonth() + 1); return Math.round((t - new Date(now.getFullYear(), now.getMonth(), now.getDate())) / 86400000); };
    card.querySelector('.pk-sb-total').textContent = `${money(subs.reduce((a, s) => a + s.v, 0), 'COP')}/${tr(w, 'mes', 'mo')}`;
    const sorted = subs.map((s, i) => ({ ...s, i, in: nextIn(s.d) })).sort((a, b) => a.in - b.in);
    card.querySelector('.pk-sb-list').innerHTML = sorted.map(s => `<div class="pk-row${s.in <= 2 ? ' due' : ''}"><span class="pk-grow">${esc(s.n)}<small class="pk-sub"> · ${s.in === 0 ? tr(w, 'hoy', 'today') : s.in === 1 ? tr(w, 'mañana', 'tomorrow') : tr(w, `en ${s.in} días`, `in ${s.in} days`)}</small></span><b>${money(s.v, 'COP')}</b><button class="pk-x" data-pk="del" data-i="${s.i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        add: (card, w, t) => { const v = +card.querySelector('.pk-amt').value, d = +card.querySelector('.pk-day').value || 1; if (!t.value.trim() || !v) return; const s = list(w, 's', []); s.push({ n: t.value.trim(), v, d: clamp(d, 1, 31) }); save(w, 's', s); card.querySelectorAll('.pk-row2 .pk-in').forEach(i => i.value = ''); },
        del: (card, w, b) => { const s = list(w, 's', []); s.splice(+b.dataset.i, 1); save(w, 's', s); },
    }
});

// ================= Study and tools =================
const WORDS = [['serendipity', 'casualidad afortunada', 'Finding the café was pure serendipity.'], ['resilient', 'resiliente, que se recupera', 'She is resilient after every setback.'], ['thoughtful', 'considerado, atento', 'What a thoughtful gift.'], ['eager', 'con muchas ganas', 'He is eager to learn.'], ['bargain', 'ganga', 'These shoes were a bargain.'], ['overwhelmed', 'abrumado', 'I feel overwhelmed by work.'], ['deadline', 'fecha límite', 'The deadline is on Friday.'], ['cozy', 'acogedor', 'A cozy room with a fireplace.'], ['awkward', 'incómodo, torpe', 'There was an awkward silence.'], ['grateful', 'agradecido', 'I am grateful for your help.'], ['reliable', 'confiable', 'A reliable car never fails you.'], ['meanwhile', 'mientras tanto', 'Meanwhile, the soup was cooking.'], ['to figure out', 'descifrar, entender', "I can't figure out this puzzle."], ['to look forward to', 'tener ganas de', 'I look forward to the weekend.'], ['to run out of', 'quedarse sin', 'We ran out of milk.'], ['wholesome', 'sano, edificante', 'A wholesome family movie.'], ['to procrastinate', 'aplazar, dejar para luego', 'Stop procrastinating and start.'], ['breakthrough', 'gran avance', 'The vaccine was a breakthrough.'], ['to cherish', 'atesorar, apreciar', 'Cherish every moment.'], ['outstanding', 'sobresaliente', 'An outstanding performance.'], ['to embrace', 'acoger, abrazar', 'Embrace the change.'], ['nonetheless', 'sin embargo', 'It was hard; nonetheless, we won.'], ['to tackle', 'abordar', "Let's tackle this problem."], ['insight', 'percepción, idea clara', 'Thanks for the insight.'], ['to wander', 'deambular', 'We wandered around the old town.'], ['fierce', 'feroz, intenso', 'A fierce competition.'], ['to strive', 'esforzarse', 'Strive for progress, not perfection.'], ['genuine', 'auténtico', 'A genuine smile.'], ['to thrive', 'prosperar', 'Plants thrive in sunlight.'], ['bittersweet', 'agridulce', 'A bittersweet goodbye.'], ['to overcome', 'superar', 'You can overcome any fear.'], ['vivid', 'vívido', 'A vivid dream.'], ['to commute', 'viajar al trabajo', 'I commute by bike.'], ['to cope with', 'lidiar con', 'How do you cope with stress?'], ['steady', 'constante, estable', 'Slow and steady wins the race.'], ['to hang out', 'pasar el rato', "Let's hang out tonight."], ['worthwhile', 'que vale la pena', 'A worthwhile effort.'], ['to brag', 'presumir', "Don't brag about it."], ['clumsy', 'torpe', "I'm so clumsy today."], ['to set up', 'configurar, montar', 'Set up your new desk.']];
def('wordday', 320, w => `${head(tr(w, 'Palabra del día', 'Word of the day'), `<span><button class="pk-x" data-pk="prev">${gl('E76B')}</button><button class="pk-x" data-pk="next">${gl('E76C')}</button></span>`)}
    <div class="pk-wd-w"></div><div class="pk-wd-m"></div><div class="pk-wd-e"></div>`,
(card, w, now) => {
    const base = Math.floor((now - new Date(2024, 0, 1)) / 86400000), off = load(w, 'off', 0), [word, mean, ex] = WORDS[((base + off) % WORDS.length + WORDS.length) % WORDS.length];
    card.querySelector('.pk-wd-w').textContent = word;
    card.querySelector('.pk-wd-m').textContent = mean;
    card.querySelector('.pk-wd-e').textContent = `“${ex}”`;
}, { act: { prev: (card, w) => save(w, 'off', load(w, 'off', 0) - 1), next: (card, w) => save(w, 'off', load(w, 'off', 0) + 1) } });

// Class (or work) schedule: today's blocks, the current one highlighted and the next one.
def('schedule', 310, w => `${head(tr(w, 'Horario', 'Schedule'), '<span class="pk-sub pk-sc-day"></span>')}<div class="pk-mid pk-sc-now"></div><div class="pk-list pk-sc-list"></div>
    <div class="pk-row2"><input class="pk-in pk-time-in" type="time" value="08:00"><input class="pk-in" data-pk-enter="add" placeholder="${tr(w, 'Materia o actividad', 'Class or activity')}"></div>`,
(card, w, now) => {
    const all = list(w, 'w', { 1: [['07:00', 'Matemáticas'], ['09:00', 'Inglés'], ['11:00', 'Física']], 2: [['08:00', 'Historia'], ['10:00', 'Química']], 3: [['07:00', 'Matemáticas'], ['10:00', 'Educación física']], 4: [['08:00', 'Literatura'], ['10:00', 'Biología']], 5: [['07:00', 'Inglés'], ['09:00', 'Arte']] });
    const today = (all[now.getDay()] || []).slice().sort((a, b) => a[0].localeCompare(b[0])), nowHm = `${pad(now.getHours())}:${pad(now.getMinutes())}`;
    let cur = -1; today.forEach((b, i) => { if (b[0] <= nowHm) cur = i; });
    card.querySelector('.pk-sc-day').textContent = cap(now.toLocaleDateString(lang(w), { weekday: 'long' }));
    card.querySelector('.pk-sc-now').textContent = !today.length ? tr(w, 'Hoy no hay nada', 'Nothing today') : cur >= 0 && cur < today.length ? `${tr(w, 'Ahora', 'Now')}: ${today[cur][1]}` : `${tr(w, 'Primero', 'First')}: ${today[0][1]} ${tr(w, 'a las', 'at')} ${today[0][0]}`;
    card.querySelector('.pk-sc-list').innerHTML = today.map((b, i) => `<div class="pk-row${i === cur ? ' now' : i < cur ? ' done' : ''}"><b class="pk-at">${b[0]}</b><span class="pk-grow">${esc(b[1])}</span><button class="pk-x" data-pk="del" data-i="${i}">${gl('E711')}</button></div>`).join('');
}, {
    act: {
        add: (card, w, t) => { if (!t.value.trim()) return; const d = new Date().getDay(), all = load(w, 'w', {}); (all[d] ??= []).push([card.querySelector('.pk-time-in').value || '08:00', t.value.trim()]); save(w, 'w', all); t.value = ''; },
        del: (card, w, b) => { const d = new Date().getDay(), all = load(w, 'w', {}); const day = (all[d] || []).sort((a, b) => a[0].localeCompare(b[0])); day.splice(+b.dataset.i, 1); all[d] = day; save(w, 'w', all); },
    }
});

// Calculator: only digits and + − × ÷ % ( ) . reach the evaluation.
const calc = {};
def('calculator', 260, w => `<div class="pk-calc-d"><small class="pk-calc-e"></small><b class="pk-calc-v">0</b></div><div class="pk-calc">${['C', '(', ')', '÷', '7', '8', '9', '×', '4', '5', '6', '−', '1', '2', '3', '+', '%', '0', '.', '='].map(k => `<button class="pk-ck${'÷×−+='.includes(k) ? ' op' : k === 'C' ? ' fn' : ''}" data-pk="k" data-k="${k}">${k}</button>`).join('')}</div>`,
(card, w) => { const c = (calc[w.Id] ??= { e: '', v: '0' }); card.querySelector('.pk-calc-e').textContent = c.e; card.querySelector('.pk-calc-v').textContent = c.v; }, {
    act: {
        k: (card, w, b) => {
            const c = calc[w.Id], k = b.dataset.k;
            if (k === 'C') { c.e = ''; c.v = '0'; return; }
            if (k === '=') {
                const expr = c.e.replace(/×/g, '*').replace(/÷/g, '/').replace(/−/g, '-').replace(/(\d+(?:\.\d+)?)%/g, '($1/100)');
                if (!/^[0-9+\-*/().\s]*$/.test(expr) || !expr) return;
                try { const r = Function(`"use strict";return (${expr})`)(); c.v = Number.isFinite(r) ? String(+r.toFixed(10)) : 'Error'; c.e += ' ='; c.done = true; } catch { c.v = 'Error'; }
                return;
            }
            if (c.done) { c.e = '÷×−+%'.includes(k) ? c.v : ''; c.done = false; }
            c.e += k; c.v = c.e;
        }
    }
});

const UNITS = [
    ['Longitud', 'Length', [['m', 1], ['km', 1000], ['cm', 0.01], ['mm', 0.001], ['mi', 1609.344], ['ft', 0.3048], ['in', 0.0254]]],
    ['Peso', 'Weight', [['kg', 1], ['g', 0.001], ['lb', 0.45359237], ['oz', 0.028349523]]],
    ['Volumen', 'Volume', [['L', 1], ['ml', 0.001], ['gal', 3.785411784], ['cup', 0.24]]],
    ['Velocidad', 'Speed', [['km/h', 1], ['m/s', 3.6], ['mph', 1.609344], ['kn', 1.852]]],
    ['Temperatura', 'Temperature', [['°C'], ['°F'], ['K']]],
];
const tempConv = (v, a, b) => { const c = a === '°C' ? v : a === '°F' ? (v - 32) * 5 / 9 : v - 273.15; return b === '°C' ? c : b === '°F' ? c * 9 / 5 + 32 : c + 273.15; };
const unitSt = w => { const s = load(w, 'st', null); return s && typeof s.cat === 'number' ? s : { cat: 0, v: 1, a: 1, b: 0 }; };
def('units', 300, w => `${head(tr(w, 'Conversor de unidades', 'Unit converter'))}<div class="pk-chips pk-chips-sm pk-un-cats">${UNITS.map((u, i) => `<button class="pk-chip" data-pk="cat" data-c="${i}">${tr(w, u[0], u[1])}</button>`).join('')}</div>
    <div class="pk-cvt"><input class="pk-in pk-un-v" type="number" data-pk-input="val"><button class="pk-chip on" data-pk="from"></button></div><div class="pk-cvt"><b class="pk-big pk-un-r"></b><button class="pk-chip on" data-pk="to"></button></div>`,
(card, w) => {
    const st = unitSt(w), us = UNITS[st.cat % UNITS.length][2];
    card.querySelectorAll('.pk-un-cats .pk-chip').forEach(c => c.classList.toggle('on', +c.dataset.c === st.cat));
    const vi = card.querySelector('.pk-un-v'); if (document.activeElement !== vi) vi.value = st.v;
    const a = us[st.a % us.length], b = us[st.b % us.length];
    card.querySelector('[data-pk="from"]').textContent = a[0]; card.querySelector('[data-pk="to"]').textContent = b[0];
    const v = +vi.value || 0, r = a.length === 1 ? tempConv(v, a[0], b[0]) : v * a[1] / b[1];
    card.querySelector('.pk-un-r').textContent = num(r, Math.abs(r) < 10 ? 3 : 1);
}, {
    act: {
        cat: (card, w, b) => save(w, 'st', { cat: +b.dataset.c, v: 1, a: 0, b: 1 }),
        val: (card, w, t) => { const s = unitSt(w); s.v = +t.value; save(w, 'st', s); refresh(card); },
        from: (card, w) => { const s = unitSt(w); s.a = (s.a + 1) % UNITS[s.cat][2].length; save(w, 'st', s); },
        to: (card, w) => { const s = unitSt(w); s.b = (s.b + 1) % UNITS[s.cat][2].length; save(w, 'st', s); },
    }
});

// Colour palette: five harmonious colours; a tap copies the hex code.
const hsl2hex = (h, s, l) => { s /= 100; l /= 100; const k = n => (n + h / 30) % 12, a = s * Math.min(l, 1 - l), f = n => l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1)); return '#' + [f(0), f(8), f(4)].map(x => Math.round(x * 255).toString(16).padStart(2, '0')).join(''); };
function palette() {
    const h = Math.random() * 360, mode = Math.floor(Math.random() * 3);
    return [...Array(5)].map((_, i) => mode === 0 ? hsl2hex((h + i * 24) % 360, 55 + i * 5, 30 + i * 11) : mode === 1 ? hsl2hex((h + (i % 2) * 180 + i * 8) % 360, 60, 28 + i * 12) : hsl2hex((h + i * 72) % 360, 58, 55));
}
def('palette', 320, w => `${head(tr(w, 'Paleta de colores', 'Colour palette'), `<button class="pk-x" data-pk="new">${gl('E72C')}</button>`)}<div class="pk-pal"></div><div class="pk-sub pk-pal-s">${tr(w, 'Toca un color para copiar su código', 'Tap a colour to copy its code')}</div>`,
(card, w) => {
    const p = load(w, 'p', null) || (() => { const x = ['#264653', '#2a9d8f', '#e9c46a', '#f4a261', '#e76f51']; save(w, 'p', x); return x; })();
    const box = card.querySelector('.pk-pal'), key = p.join();
    if (box.dataset.v === key) return;
    box.dataset.v = key;
    box.innerHTML = p.map(c => `<button class="pk-sw" data-pk="copy" data-c="${c}" style="background:${c}"><span>${c.toUpperCase()}</span></button>`).join('');
}, {
    act: {
        new: (card, w) => save(w, 'p', palette()),
        copy: (card, w, b) => { copyText(b.dataset.c.toUpperCase()).then(() => { card.querySelector('.pk-pal-s').textContent = tr(w, `${b.dataset.c.toUpperCase()} copiado`, `${b.dataset.c.toUpperCase()} copied`); }).catch(() => { }); },
    }
});

def('password', 320, w => `${head(tr(w, 'Generador de contraseñas', 'Password generator'))}<div class="pk-pw"><b class="pk-pw-v"></b><button class="pk-x" data-pk="copy">${gl('E8C8')}</button><button class="pk-x" data-pk="gen">${gl('E72C')}</button></div>
    <div class="pk-pw-meter"><i></i></div><div class="pk-row"><span class="pk-sub">${tr(w, 'Largo', 'Length')} <b class="pk-pw-len"></b></span><input type="range" class="pk-range" min="8" max="32" data-pk-input="len"></div>
    <div class="pk-chips pk-chips-sm"><button class="pk-chip" data-pk="opt" data-o="num">123</button><button class="pk-chip" data-pk="opt" data-o="sym">#$%</button><button class="pk-chip" data-pk="opt" data-o="up">ABC</button></div><div class="pk-sub pk-pw-s"></div>`,
(card, w) => {
    const st = load(w, 'st', { len: 16, num: true, sym: true, up: true });
    if (!card.dataset.pw) genPw(card, st);
    card.querySelector('.pk-pw-v').textContent = card.dataset.pw;
    card.querySelector('.pk-range').value = st.len;
    card.querySelector('.pk-pw-len').textContent = st.len;
    card.querySelectorAll('[data-pk="opt"]').forEach(c => c.classList.toggle('on', !!st[c.dataset.o]));
    const pool = 26 + (st.up ? 26 : 0) + (st.num ? 10 : 0) + (st.sym ? 20 : 0), bits = st.len * Math.log2(pool);
    card.querySelector('.pk-pw-meter i').style.width = `${clamp(bits / 128, 0.1, 1) * 100}%`;
    card.querySelector('.pk-pw-meter').dataset.level = bits >= 90 ? 'strong' : bits >= 60 ? 'ok' : 'weak';
}, {
    act: {
        gen: (card, w) => genPw(card, load(w, 'st', { len: 16, num: true, sym: true, up: true })),
        len: (card, w, t) => { const s = load(w, 'st', { len: 16, num: true, sym: true, up: true }); s.len = +t.value; save(w, 'st', s); genPw(card, s); refresh(card); },
        opt: (card, w, b) => { const s = load(w, 'st', { len: 16, num: true, sym: true, up: true }); s[b.dataset.o] = !s[b.dataset.o]; save(w, 'st', s); genPw(card, s); },
        copy: (card, w) => copyText(card.dataset.pw).then(() => { card.querySelector('.pk-pw-s').textContent = tr(w, 'Copiada. Guárdala en tu gestor de contraseñas.', 'Copied. Keep it in your password manager.'); }).catch(() => { }),
    }
});
function genPw(card, st) {
    const sets = ['abcdefghijkmnopqrstuvwxyz', st.up ? 'ABCDEFGHJKLMNPQRSTUVWXYZ' : '', st.num ? '23456789' : '', st.sym ? '!@#$%&*?-_=+.:' : ''].filter(Boolean), all = sets.join('');
    const r = new Uint32Array(st.len); crypto.getRandomValues(r);
    let pw = [...r].map(x => all[x % all.length]);
    sets.forEach((s, i) => { if (i < pw.length) pw[(r[i] >> 5) % pw.length] = s[r[i] % s.length]; });
    card.dataset.pw = pw.join('');
}

// Dice and coin: tap to roll; the last rolls stay below.
const DIE = ['', '⚀', '⚁', '⚂', '⚃', '⚄', '⚅'];
def('dice', 290, w => `${head(tr(w, 'Dados y moneda', 'Dice and coin'))}<div class="pk-dice-v"></div><div class="pk-chips">${[['2d6', tr(w, '2 dados', '2 dice')], ['d20', 'D20'], ['coin', tr(w, 'Moneda', 'Coin')], ['d100', '1–100']].map(([k, n]) => `<button class="pk-chip" data-pk="roll" data-k="${k}">${n}</button>`).join('')}</div><div class="pk-sub pk-dice-h"></div>`,
(card, w) => {
    const h = load(w, 'h', []);
    if (!card.querySelector('.pk-dice-v').innerHTML) card.querySelector('.pk-dice-v').innerHTML = `<b class="pk-die">⚄</b><b class="pk-die">⚂</b>`;
    card.querySelector('.pk-dice-h').textContent = h.length ? `${tr(w, 'Antes', 'Before')}: ${h.slice(-5).reverse().join(' · ')}` : '';
}, {
    act: {
        roll: (card, w, b) => {
            const r = n => 1 + (crypto.getRandomValues(new Uint32Array(1))[0] % n), k = b.dataset.k, v = card.querySelector('.pk-dice-v');
            let html, text;
            if (k === '2d6') { const a = r(6), c = r(6); html = `<b class="pk-die">${DIE[a]}</b><b class="pk-die">${DIE[c]}</b><span class="pk-sum">= ${a + c}</span>`; text = `${a}+${c}`; }
            else if (k === 'coin') { const c = r(2) === 1; text = c ? tr(w, 'Cara', 'Heads') : tr(w, 'Sello', 'Tails'); html = `<b class="pk-coin">${text}</b>`; }
            else { const n = r(k === 'd20' ? 20 : 100); text = String(n); html = `<b class="pk-big">${n}</b>`; }
            v.innerHTML = html; v.classList.remove('roll'); void v.offsetWidth; v.classList.add('roll');
            const h = load(w, 'h', []); h.push(text); save(w, 'h', h.slice(-10));
        }
    }
});

// Reading: the book, the page you are on and when you will finish at your pace.
def('reading', 300, w => `<div class="pk-sub pk-caps">${tr(w, 'Leyendo', 'Reading')}</div><input class="pk-ghost pk-title-in" data-pk-input="title">
    <div class="pk-row"><span class="pk-big pk-rd-p"></span><span class="pk-sub pk-grow"> / <input class="pk-ghost pk-num pk-num-sm" type="number" data-pk-input="total"> ${tr(w, 'págs.', 'pages')}</span></div>
    <div class="pk-bar pk-bar-big"><i></i></div><div class="pk-sub pk-rd-s"></div><div class="pk-chips">${[1, 5, 10, 25].map(n => `<button class="pk-chip" data-pk="add" data-n="${n}">+${n}</button>`).join('')}<button class="pk-chip" data-pk="add" data-n="-1">−1</button></div>`,
(card, w, now) => {
    const st = list(w, 'st', { title: tr(w, 'Cien años de soledad', 'One Hundred Years of Solitude'), total: 471, page: 120, start: dayKey(new Date(+now - 10 * 86400000)) });
    const ti = card.querySelector('.pk-title-in'), to = card.querySelector('.pk-num');
    if (document.activeElement !== ti) ti.value = st.title;
    if (document.activeElement !== to) to.value = st.total;
    card.querySelector('.pk-rd-p').textContent = st.page;
    card.querySelector('.pk-bar i').style.width = `${clamp(st.page / Math.max(1, st.total), 0, 1) * 100}%`;
    const days = Math.max(1, (now - new Date(st.start + 'T00:00')) / 86400000), pace = st.page / days;
    const end = new Date(+now + (st.total - st.page) / Math.max(0.1, pace) * 86400000);
    card.querySelector('.pk-rd-s').textContent = st.page >= st.total ? tr(w, '¡Libro terminado!', 'Book finished!') : tr(w, `${Math.round(pace)} págs. al día · lo terminas el ${end.toLocaleDateString('es-ES', { day: 'numeric', month: 'short' })}`, `${Math.round(pace)} pages a day · done by ${end.toLocaleDateString('en-US', { day: 'numeric', month: 'short' })}`);
}, {
    act: {
        title: (card, w, t) => { const s = load(w, 'st', {}); s.title = t.value; save(w, 'st', s); },
        total: (card, w, t) => { const s = load(w, 'st', {}); s.total = +t.value || 1; save(w, 'st', s); },
        add: (card, w, b) => { const s = load(w, 'st', { total: 300, page: 0, start: dayKey() }); s.page = clamp(s.page + +b.dataset.n, 0, s.total); save(w, 'st', s); },
    }
});

def('splitbill', 300, w => `${head(tr(w, 'Dividir la cuenta', 'Split the bill'))}<div class="pk-cvt"><input class="pk-in pk-sp-t" type="number" data-pk-input="total" placeholder="${tr(w, 'Total', 'Total')}"></div>
    <div class="pk-row"><span class="pk-sub pk-grow">${tr(w, 'Propina', 'Tip')}</span><span class="pk-chips pk-chips-sm">${[0, 10, 15, 20].map(p => `<button class="pk-chip" data-pk="tip" data-p="${p}">${p}%</button>`).join('')}</span></div>
    <div class="pk-row"><span class="pk-sub pk-grow">${tr(w, 'Personas', 'People')}</span><button class="pk-x" data-pk="pp" data-d="-1">−</button><b class="pk-sp-n"></b><button class="pk-x" data-pk="pp" data-d="1">+</button></div>
    <div class="pk-sub">${tr(w, 'Cada uno paga', 'Each pays')}</div><div class="pk-big pk-sp-r"></div><div class="pk-sub pk-sp-s"></div>`,
(card, w) => {
    const st = list(w, 'st', { total: 180000, tip: 10, n: 4 }), ti = card.querySelector('.pk-sp-t');
    if (document.activeElement !== ti) ti.value = st.total;
    card.querySelectorAll('[data-pk="tip"]').forEach(c => c.classList.toggle('on', +c.dataset.p === st.tip));
    card.querySelector('.pk-sp-n').textContent = st.n;
    const all = (+ti.value || 0) * (1 + st.tip / 100);
    card.querySelector('.pk-sp-r').textContent = money(all / st.n, 'COP');
    card.querySelector('.pk-sp-s').textContent = `${tr(w, 'Total con propina', 'Total with tip')}: ${money(all, 'COP')}`;
}, {
    act: {
        total: (card, w, t) => { const s = load(w, 'st', { total: 0, tip: 10, n: 2 }); s.total = +t.value || 0; save(w, 'st', s); refresh(card); },
        tip: (card, w, b) => { const s = load(w, 'st', { total: 0, tip: 10, n: 2 }); s.tip = +b.dataset.p; save(w, 'st', s); },
        pp: (card, w, b) => { const s = load(w, 'st', { total: 0, tip: 10, n: 2 }); s.n = clamp(s.n + +b.dataset.d, 1, 50); save(w, 'st', s); },
    }
});

def('translate', 320, w => `${head(tr(w, 'Traducir', 'Translate'))}<textarea class="pk-in pk-tr-in" rows="3" data-pk-enter="go" placeholder="${tr(w, 'Escribe y pulsa Enter…', 'Type and press Enter…')}"></textarea>
    <div class="pk-row"><span class="pk-sub pk-grow">${tr(w, 'Al', 'To')}</span><span class="pk-chips pk-chips-sm">${[['en', tr(w, 'Inglés', 'English')], ['es', tr(w, 'Español', 'Spanish')], ['fr', tr(w, 'Francés', 'French')], ['pt', tr(w, 'Portugués', 'Portuguese')]].map(([c, n]) => `<button class="pk-chip" data-pk="to" data-l="${c}">${n}</button>`).join('')}</span></div>
    <button class="pk-btn pk-main pk-wide" data-pk="go">${tr(w, 'Traducir en Google', 'Translate on Google')}</button>`,
(card, w) => { const to = load(w, 'to', isEn(w) ? 'es' : 'en'); card.querySelectorAll('[data-pk="to"]').forEach(c => c.classList.toggle('on', c.dataset.l === to)); },
{
    act: {
        to: (card, w, b) => save(w, 'to', b.dataset.l),
        go: (card, w) => { const t = card.querySelector('.pk-tr-in'); if (!t.value.trim()) return; open(`https://translate.google.com/?sl=auto&tl=${load(w, 'to', 'en')}&text=${encodeURIComponent(t.value.trim())}&op=translate`); t.blur(); },
    }
});

})();
