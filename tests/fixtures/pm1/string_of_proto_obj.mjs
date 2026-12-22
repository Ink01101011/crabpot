function F() { this.a = 1; }
F.prototype.toString = function () { return 'F' + this.a; };
function G() {}
export function probe() { return [String(new F()), `${new F()}`, new F() + '', String(new G())].join('|'); }
