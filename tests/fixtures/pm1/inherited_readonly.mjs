const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() { const p = {}; Object.defineProperty(p, 'k', { value: 1 }); const o = Object.create(p); return [t(() => { o.k = 2; return o.k; }), Object.hasOwn(o, 'k')].join('|'); }
