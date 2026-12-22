const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
function G() {}
export function probe() { const o = {}; const n = 1; G.prototype = 3; return [t(() => o instanceof n), t(() => o instanceof o), t(() => o instanceof G)].join('|'); }
