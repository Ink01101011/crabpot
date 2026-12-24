class A { n = 1; h: any; constructor() { this.h = this.m.bind(this); } m() { return 'A' + this.n; } }
class B extends A { m() { return 'B' + this.n; } }
console.log(new A().h(), new B().h());
export {};
