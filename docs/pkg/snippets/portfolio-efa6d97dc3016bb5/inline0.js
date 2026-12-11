
        export function page_frame(link, sounds, hot, mood) { const h = window.__site; if (h) h.frame(link, sounds, hot, mood); }
        export function page_flag(name) { const h = window.__site; return !!(h && h.flags && h.flags[name]); }
        export function page_start() { const h = window.__site; return h && h.page != null ? h.page : -1; }
        export function page_set(p) { const h = window.__site; if (h && h.setPage) h.setPage(p); }
        export function page_touch() { const h = window.__site; return !!(h && h.touch); }
        export function page_save(s) { const h = window.__site; if (h && h.save) h.save(s); }
        export function page_load() { const h = window.__site; return (h && h.load && h.load()) || ''; }
    