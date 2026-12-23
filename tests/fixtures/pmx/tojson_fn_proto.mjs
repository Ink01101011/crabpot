function F(v) { this.v = v; }
F.prototype.toJSON = function () { return "j" + this.v; };
export function probe() { return JSON.stringify({ a: new F(1), b: [new F(2)] }); }
