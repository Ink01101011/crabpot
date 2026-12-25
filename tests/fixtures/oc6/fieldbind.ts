class B { n = 1; h: any; constructor() { this.h = this.onX.bind(this); } onX() { return this.n; } }
const b = new B(); console.log(b.h()); b.n = 5; const h = b.h; console.log(h());
export {};
