class A { n: number; constructor() { const g = (): any => { return { k: 7 }; }; this.n = g().k; } }
class B extends A { }
export function probe() { return String(new B().n); }
