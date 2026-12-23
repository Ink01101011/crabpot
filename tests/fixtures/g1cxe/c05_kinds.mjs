const t = f => { try { const r = f(); return r === undefined ? "undefined" : typeof r } catch (e) { return e.name + ": " + e.message } };
class P { constructor() { return { own: 1 } } }
class A { static x = 1; static f() { return this.x } }
class B2 extends Error { constructor(m) { super(m); this.name = "B2" } }
function mk(C, a) { return C(a) }
export function probe() { return [t(() => mk(P)), t(() => mk(A)), t(() => mk(B2, "m")), t(() => mk(A.f)), t(() => new B2("q").message)].join("|") }
