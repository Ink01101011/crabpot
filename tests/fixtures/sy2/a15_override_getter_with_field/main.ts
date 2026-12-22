class A { get v() { return 'getter'; } }
class B extends A { v = 'field'; }
export function probe() { const b = new B(); return [b.v, new A().v, Object.keys(b).join()].join('|'); }
