function f() { return 1; }
class A { }
class B extends A { }
export function probe() { const pf = Object.getPrototypeOf(f), pa = Object.getPrototypeOf(A); return [pf === pa, typeof pa, typeof pf].join('|'); }
