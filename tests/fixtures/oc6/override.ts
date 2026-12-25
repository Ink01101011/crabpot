class A { n = 1; m(k: number) { return this.n + k; } run() { return [1, 2].map(this.m, this); } }
class B extends A { m(k: number, i?: number) { return 100 * k + this.n; } }
console.log(new A().run().join(), new B().run().join());
export {};
