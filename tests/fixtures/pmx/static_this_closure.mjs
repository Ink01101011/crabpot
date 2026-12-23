class A { static tag = "a"; static f() { return [1].map(() => this.tag).join(); } }
class B extends A { static tag = "b"; }
export function probe() { return A.f() + B.f(); }
