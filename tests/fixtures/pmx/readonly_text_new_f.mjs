function F() {}
F.prototype.x = 1;
Object.freeze(F.prototype);
export function probe() { const o = new F(); let r; try { o.x = 2; r = "ok " + o.x; } catch (e) { r = e.constructor.name + ": " + e.message; } return r; }
