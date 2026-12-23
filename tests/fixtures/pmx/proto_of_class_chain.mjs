class A { }
class B extends A { }
class C extends B { }
export function probe() { return [Object.getPrototypeOf(B) === A, Object.getPrototypeOf(C) === B, Object.getPrototypeOf(C) === A, typeof Object.getPrototypeOf(A)].join('|'); }
