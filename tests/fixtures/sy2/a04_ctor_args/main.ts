class A { a: number; b: number; constructor(a: number, b = 10) { this.a = a; this.b = b; } }
class B extends A { }
class C extends A { c: number; constructor(x: number) { const y = x * 2; super(y, x + 1); this.c = y + this.a; } }
export function probe() { const b = new (B as any)(1, 2, 3); const b2 = new (B as any)(5); const c = new C(3); return [b.a, b.b, b2.a, b2.b, c.a, c.b, c.c, B.length, C.length].join('|'); }
