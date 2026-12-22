const base = Object.freeze({ k: 1 });
function F() {}
F.prototype = base;
export function probe() { const o = new F(); let r; try { o.k = 9; r = "ok:" + o.k; } catch (e) { r = e.constructor.name + ": " + e.message; } return [r, base.k].join("|"); }
