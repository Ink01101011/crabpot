function Pt(x) { this.x = x; }
Pt.prototype.dbl = function () { return this.x * 2; };
function make(C, v) { return new C(v); }
export function probe() { const p = make(Pt, 4); return [p.dbl(), p instanceof Pt].join('|'); }
