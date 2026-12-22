class A { }
class B extends A { toString() { return 'B:' + super.toString(); } }
export function probe() { return String(new B()); }
