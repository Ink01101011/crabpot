class A { }
class B extends A { }
class C extends B { }
export function probe() { const out = []; let p = C; while (p !== null) { out.push(typeof p); p = Object.getPrototypeOf(p); } return out.join(','); }
