class A {}
class B extends A {}
class C extends A {}
export function probe() { const b = new B(); return [b instanceof C, new C() instanceof B, b instanceof A, new A() instanceof B].join('|'); }
