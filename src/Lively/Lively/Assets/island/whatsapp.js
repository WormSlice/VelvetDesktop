// WhatsApp Web inside the island's WhatsApp pod: one column at a time (the chat list, or the open chat with the
// pod's "‹ Chats" button to go back), fitted to the pod's width. The host runs this file when the page is created
// and again each time the pod opens, so it can be updated without restarting anything: everything lives on
// window.__wp and the listeners call through it.
(() => {
    if (location.host !== 'web.whatsapp.com') return;
    const W = window.__wp = window.__wp || { showList: true, lastChat: null, lastLogin: null, cache: null, queued: false };
    const FULL = 'flex:1 1 auto !important; max-width:none !important; width:auto !important; min-width:0 !important';
    const post = m => { try { window.chrome.webview.postMessage(JSON.stringify(m)); } catch (e) { } };

    // The row holding the chat-list column and, to its right, the conversation (or the empty pane before one
    // opens). Only something beside the list counts: the list's own header sits above it, in the same column.
    W.columns = () => {
        const side = document.getElementById('side'), main = document.getElementById('main');
        if (!side) return null;
        const c = W.cache;
        if (c && c.row.isConnected && c.col.contains(side) && (!main || c.row.contains(main))) return c;
        let row = null, col = null;
        for (let a = side; a.parentElement && a.parentElement !== document.body; a = a.parentElement) {
            const p = a.parentElement;
            const right = a.getBoundingClientRect().right - 2;
            if (main ? p.contains(main) : [...p.children].some(k => k !== a && k.getBoundingClientRect().left >= right && k.getBoundingClientRect().width > 150)) {
                row = p; col = a; break;
            }
        }
        if (!row) return null;
        // What sits right of the list (by position: the page may reorder its columns); the icon rail is left of it.
        const right = col.getBoundingClientRect().right - 2;
        const beside = [...row.children].filter(k => k !== col && (k.getBoundingClientRect().left >= right || (main && k.contains(main))));
        // And left of the chat list, at any level: WhatsApp's icon rail (calls, status, communities...).
        const edge = side.getBoundingClientRect().left + 2;
        const rail = [];
        for (let x = side; x.parentElement && x !== document.body; x = x.parentElement)
            for (const k of x.parentElement.children) {
                const r = k.getBoundingClientRect();
                if (k !== x && !beside.includes(k) && r.width > 0 && r.right <= edge) rail.push(k);
            }
        return W.cache = { row, col, beside, rail };
    };

    W.apply = () => {
        W.queued = false;
        // Signed out: the QR page (a canvas, and no chat list yet). The host zooms out for it.
        const login = !document.getElementById('side') && !!document.querySelector('canvas');
        if (login !== W.lastLogin) { W.lastLogin = login; post({ wp: 'login', on: login }); }
        const c = W.columns();
        if (!c) return;
        const main = document.getElementById('main');
        const chat = !!main && !W.showList;
        // Nothing wider than the pod: the page's own minimum widths are made for a browser window.
        for (let x = document.getElementById('side'); x && x !== document.documentElement; x = x.parentElement) {
            x.style.minWidth = '0';
            x.style.maxWidth = '100vw';
        }
        for (const r of c.rail) r.style.setProperty('display', 'none', 'important');
        // List: the list alone. Chat: the conversation alone.
        c.col.style.cssText = chat ? 'display:none !important' : FULL;
        for (const o of new Set([...c.beside, ...[...c.row.children].filter(k => main && k.contains(main))]))
            o.style.cssText = chat ? (o.contains(main) ? FULL : '') : 'display:none !important';
        // On the list: only the chats and the search box to find one. The rest of the list's column (WhatsApp's
        // header, filters, notices and the "get the app" promo) goes.
        const list = document.getElementById('pane-side') || document.getElementById('side');
        if (!chat && list && c.col.contains(list)) {
            for (let x = list; x !== c.col && x.parentElement; x = x.parentElement) {
                for (const k of x.parentElement.children) {
                    if (k === x || k.tagName === 'STYLE' || k.tagName === 'SCRIPT') continue;
                    if (k.matches('[contenteditable="true"], input') || k.querySelector('[contenteditable="true"], input')) continue;
                    k.style.setProperty('display', 'none', 'important');
                }
            }
        }
        if (chat !== W.lastChat) { W.lastChat = chat; post({ wp: 'state', chat }); }
    };

    // A timer, not an animation frame: frames do not run while the pod (and so the page) is hidden.
    W.later = () => { if (!W.queued) { W.queued = true; setTimeout(() => W.apply(), 30); } };
    W.onClick = e => {
        if (e.target.closest && e.target.closest('#side'))
            setTimeout(() => { if (document.getElementById('main')) { W.showList = false; W.apply(); } }, 250);
    };
    window.__wpBack = () => { W.showList = true; W.apply(); };

    if (!W.installed) {
        W.installed = true;
        document.addEventListener('click', e => W.onClick(e), true);
        // The document exists from the start; its root element may not yet.
        new MutationObserver(() => W.later()).observe(document, { childList: true, subtree: true });
        // The style goes in once the page has its <head> (anything added to a bare document would replace the page).
        const addStyle = () => {
            if (document.getElementById('wp-style') || !document.head) return;
            const css = document.createElement('style');
            css.id = 'wp-style';
            css.textContent = 'html, body { overflow-x: hidden !important; min-width: 0 !important; }';
            document.head.appendChild(css);
        };
        if (document.head) addStyle(); else document.addEventListener('DOMContentLoaded', addStyle);
    }
    W.cache = null; // re-run: find the columns afresh
    W.later();
})();
