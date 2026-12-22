class A { a = 1; }
class B extends A { b = 2; }
export function probe() { return JSON.stringify(new B()); }
