class B { n = 1; constructor() { this.onX = this.onX.bind(this); } onX() { return this.n; } }
const b = new B(); const f = b.onX; console.log(f(), b.onX(), Object.keys(b).join());
export {};
