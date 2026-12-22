class A { async load() { return 1; } }
class B extends A { }
export function probe() { return typeof new B().load; }
