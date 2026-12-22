export class Base { n: number; constructor(n: number) { this.n = n; } get() { return this.n; } static make(n: number) { return new Base(n); } }
