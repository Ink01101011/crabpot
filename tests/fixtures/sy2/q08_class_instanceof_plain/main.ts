class A {}
class B extends A {}
export function probe() { const b = new B(); return [b instanceof A, b instanceof B, new A() instanceof B, ({}) instanceof A].join('|'); }
