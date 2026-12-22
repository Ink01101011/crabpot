class K { }
function F() {}
F.prototype = Object.create(K.prototype);
export function probe() { const f = new F(); return [f instanceof K, f instanceof F].join(","); }
