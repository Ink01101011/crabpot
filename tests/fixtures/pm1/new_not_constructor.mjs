const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() { const n = 5; const o = { x: 1 }; return [t(() => new n()), t(() => new o.x())].join('|'); }
