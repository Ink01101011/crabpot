class A { n = 0; constructor(flag: boolean) { if (flag) { this.n = 1; return this; } this.n = 2; } }
class B extends A { m = 3; constructor() { super(true); this.m = this.n + 10; } }
class C extends B { }
export function probe() { const c = new C(); return [c.n, c.m, c instanceof C, new A(false).n].join('|'); }
