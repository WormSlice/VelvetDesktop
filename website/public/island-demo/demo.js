'use strict';
// Website demo of Velvet Desktop's Dynamic Island: the app's own island page (island.js / island.css), fed with sample
// data instead of the desktop host. The page around it can steer it with postMessage({ wl: ... }).
// Options in the hash: #theme=aurora&joined=1&pods=0&auto=1

(() => {
    const opts = Object.fromEntries(new URLSearchParams(location.hash.slice(1)));
    // Narrow frames (phones) get the whole island scaled down, so its widest views still fit.
    const fit = () => { document.documentElement.style.zoom = innerWidth < 500 ? String(Math.max(0.62, innerWidth / 500)) : ''; };
    fit();
    addEventListener('resize', fit);
    const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

    const songs = ['Luz de neón', 'Olas al atardecer', 'Ciudad pastel', 'Constelación', 'Vinilo de medianoche', 'Cielo de verano', 'Sakura nocturno']
        .map(name => ({ name, url: '' }));
    // The hero has room for one pod a side; the island section for more.
    const demoPods = opts.pods === '0' ? [] : opts.pods === '1' ? [
        { id: 'music', side: 'left', type: 'music', title: 'Mi música', songs },
        { id: 'line', side: 'right', type: 'photo', title: 'Línea', photo: '../img/line-art.jpg' }
    ] : [
        { id: 'music', side: 'left', type: 'music', title: 'Mi música', songs },
        { id: 'city', side: 'left', type: 'photo', title: 'Ciudad pastel', photo: '../img/pastel-city.jpg' },
        { id: 'line', side: 'right', type: 'photo', title: 'Línea', photo: '../img/line-art.jpg' }
    ];
    let theme = opts.theme || 'negro', joined = opts.joined === '1';
    const sendPods = () => onHostMessage({ data: { action: 'pods', state: { joined, theme, color: '#ff6a45', pods: demoPods } } });

    // What is playing (the island's mini view and, on hover, the player).
    const media = { Title: 'Olas al atardecer', Artist: 'Velvet Desktop', Playing: true, Position: 48, Duration: 214, Art: '../wallpapers/waves/thumbnail.jpg' };
    const sendMedia = () => onHostMessage({ data: { action: 'media', state: { ...media } } });

    const notices = [
        { app: 'Velvet Desktop', title: 'Fondo aplicado', body: 'Olas al atardecer ya está en tu escritorio.', icon: '../logo.png' },
        { app: 'Calendario', title: 'Revisión del proyecto', body: 'Empieza en 10 minutos.', icon: null },
        { app: 'Mensajes', title: 'Lucía', body: '¿Te paso las fotos del viaje?', icon: null }
    ];
    let noticeAt = 0;
    const notify = () => onHostMessage({ data: { action: 'notify', state: notices[noticeAt++ % notices.length] } });
    let volume = 40;
    const osd = () => { volume = volume >= 80 ? 30 : volume + 12; onHostMessage({ data: { action: 'osd', state: { kind: 'volume', value: volume, muted: false } } }); };

    sendPods();
    sendMedia();
    // Time moves on while the song "plays".
    setInterval(() => {
        if (!media.Playing) return;
        media.Position = (media.Position + 1) % media.Duration;
        sendMedia();
    }, 1000);

    // On its own (hero): a notification now and then, and a volume change in between.
    if (opts.auto === '1' && !reduce) {
        setTimeout(notify, 2600);
        setInterval(notify, 12000);
        setTimeout(() => { osd(); setInterval(osd, 12000); }, 8600);
    }

    // Steering from the page (the island section changes state as you scroll its story).
    addEventListener('message', e => {
        const m = e.data || {};
        if (e.origin !== location.origin) return;
        if (m.wl === 'notify') notify();
        else if (m.wl === 'osd') osd();
        else if (m.wl === 'theme') { theme = m.theme || 'negro'; sendPods(); }
        else if (m.wl === 'joined') { joined = !!m.on; sendPods(); }
        else if (m.wl === 'open') { const p = podsOnPage().find(q => q.id === m.id); if (p) setOpen(p, true); }
        else if (m.wl === 'close') podsOnPage().forEach(p => setOpen(p, false));
        else if (m.wl === 'play') { media.Playing = !!m.on; sendMedia(); }
        // As if the pointer rested on the island (its player opens).
        else if (m.wl === 'hover') { try { Function('on', 'hover = on; render();')(!!m.on); } catch { } }
    });

    // island.js keeps the built pods in a top-level `pods` binding of its own script; reach it by name.
    function podsOnPage() {
        try { return Function('return pods')(); } catch { return []; }
    }
})();
