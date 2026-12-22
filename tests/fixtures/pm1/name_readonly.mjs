const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
function f(a, b) { }
export function probe() { return t(() => { f.name = 'x'; return f.name; }); }
