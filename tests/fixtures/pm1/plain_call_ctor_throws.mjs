const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
function F() { this.a = 1; }
export function probe() { return t(() => F()); }
