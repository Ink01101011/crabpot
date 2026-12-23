class A { v = 'own'; constructor(x: any) { if (x) return x; } }
class B extends A { w = 'w'; }
export function probe() { const p: any = new B(null); const q: any = new B({ q: 1 }); return [p.v, p.w, p instanceof B, q.q, q.w, q.v, q instanceof B, JSON.stringify(q)].join('|'); }
