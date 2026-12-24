class B { n = 2; onX(k: number) { return this.n * k; } run() { return [1, 2].map(this.onX, this); } go() { const g = this.onX; return typeof g; } }
console.log(new B().run().join(), new B().go());
export {};
