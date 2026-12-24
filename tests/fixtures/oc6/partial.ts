class B { n = 3; add(a: number, b: number) { return this.n + a * b; } mk() { return this.add.bind(this, 10); } }
const f = new B().mk(); console.log(f(2), f(3), f.name);
export {};
