function F() { this.k = 1; }
F.prototype.m = function () { return 'old'; };
export function probe() { const a = new F(); F.prototype = { m() { return 'new'; } }; const b = new F(); return [a.m(), b.m(), a instanceof F, b instanceof F].join('|'); }
