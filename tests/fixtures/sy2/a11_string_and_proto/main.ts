class A { }
class B extends A { }
export function probe() { const b = new B(); return [String(b), Object.getPrototypeOf(B) === A, typeof B].join('|'); }
