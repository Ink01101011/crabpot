class A { static x = 5; static f() { const g = () => this.x; return g(); } static h(a) { const g = () => [this.x, a].join(); return g(); } }
class B extends A { static x = 6 }
export function probe() { return [A.f(), B.f(), A.h(), B.h(1)].join("|"); }
