function F() { this.seen = this.init(); }
F.prototype.init = function () { return new.target === undefined; };
export function probe() { return String(new F().seen); }
