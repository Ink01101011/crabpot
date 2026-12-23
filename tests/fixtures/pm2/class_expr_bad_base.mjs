const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() { const params = { Parent: 5 }; const p2 = {}; return [t(() => { const D = class extends params.Parent { }; return D.name; }), t(() => { const D = class extends p2.Parent { }; return D.name; })].join('|'); }
