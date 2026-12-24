class A { static n = 4; static m(k: number) { return this.n * k; } static run() { return [1, 2].map(this.m, this); } static b() { return this.m.bind(this); } }
console.log(A.run().join(), A.b()(3));
export {};
