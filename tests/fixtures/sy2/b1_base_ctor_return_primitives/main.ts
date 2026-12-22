class A { v = 1; constructor(k: number) { if (k === 0) return 5 as any; if (k === 1) return null as any; if (k === 2) return undefined as any; if (k === 3) return 'str' as any; this.v = 9; } }
class B extends A { w = 2; }
export function probe() { const r: string[] = []; for (let k = 0; k < 5; k++) { const a = new A(k); const b = new B(k); r.push([a.v, b.v, b.w, a instanceof A, b instanceof B].join(',')); } return r.join('|'); }
