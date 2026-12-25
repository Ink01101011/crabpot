class B { n = 2; onX = (k: number) => this.n * k; run() { return [1, 2].map(this.onX); } }
console.log(new B().run().join());
export {};
