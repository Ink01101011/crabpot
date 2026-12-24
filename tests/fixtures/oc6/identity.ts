class B { n = 3; m() { return this.n; } same(o: B) { return this.m === o.m; } two() { return this.m.bind(this) === this.m.bind(this); } }
const b = new B(), c = new B(); console.log(b.same(c), b.two(), b.m === b.m, b.m === c.m);
export {};
