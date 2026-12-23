const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
function g() {}
Object.defineProperty(g, 'name', { value: 'G2' });
export function probe() { return [t(() => { g.name = 'x'; return g.name; }), g.name].join('|'); }
