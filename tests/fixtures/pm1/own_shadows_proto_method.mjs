function F() { this.v = 2; }
F.prototype.m = function () { return 'proto' + this.v; };
export function probe() { const a = new F(); const b = new F(); b.m = function () { return 'own' + this.v; }; return [a.m(), b.m(), F.prototype.m.call(b)].join('|'); }
