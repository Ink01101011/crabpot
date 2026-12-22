class A { }
class B extends A { }
export function probe() { const b = new B(); return [Object.getPrototypeOf(b) === B.prototype, B.prototype instanceof A].join('|'); }
