function F() {}
function G() {}
export function probe() { const a = new F(); G.prototype = { x: 1 }; const b = new G(); return [a.constructor === F, F.prototype.constructor === F, b.x, Object.getPrototypeOf(b) === G.prototype].join('|'); }
