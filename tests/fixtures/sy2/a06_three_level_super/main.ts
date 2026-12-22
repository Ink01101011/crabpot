class A { m() { return 'A'; } }
class B extends A { m() { return 'B' + super.m(); } }
class C extends B { m() { return 'C' + super.m(); } other() { const f = () => super.m(); return f(); } }
export function probe() { const c = new C(); return [c.m(), c.other(), new B().m()].join('|'); }
