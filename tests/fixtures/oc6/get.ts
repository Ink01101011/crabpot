class A { n = 1; get(k: number) { return this.n + k; } then_() { return [1].map(this.get.bind(this)); } }
const a = new A(); const g = a.get.bind(a); console.log(a.then_().join(), g(2));
export {};
