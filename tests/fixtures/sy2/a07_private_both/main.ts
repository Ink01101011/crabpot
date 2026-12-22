class A { #x = 'ax'; ax() { return this.#x; } static isA(o: any) { return #x in o; } }
class B extends A { #x = 'bx'; bx() { return this.#x; } }
export function probe() { const b = new B(); return [b.ax(), b.bx(), A.isA(b), A.isA(new A()), A.isA({})].join('|'); }
