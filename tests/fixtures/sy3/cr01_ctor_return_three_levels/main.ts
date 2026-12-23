const box: any = { k: 0 };
class A { a = 1; constructor() { return box; } }
class B extends A { b = 2; }
class C extends B { c = 3; }
export function probe() { const c: any = new C(); const b: any = new B(); return [c === box, b === box, Object.keys(box).join(','), c.a, c instanceof C, c instanceof A].join('|'); }
