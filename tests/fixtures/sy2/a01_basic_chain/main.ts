class A { x = 1; m() { return 'a' + this.x; } get g() { return 7; } static s() { return 's'; } }
class B extends A { y = 2; constructor() { super(); } n() { return this.m() + 'b'; } }
class C extends B {}
export function probe() { const b = new B(); const c = new C(); return [b instanceof A, b.n(), Object.keys(b).join(), c.g, C.s(), Object.keys(c).join(), B.length, C.length, C.name, c instanceof B].join('|'); }
