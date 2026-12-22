class K { d: number; constructor(d: number) { this.d = d; } clone(d: number) { const C = this.constructor as any; return new C(d); } }
class L extends K { }
export function probe() { const b = new L(3).clone(4); return [b.d, b instanceof L, b instanceof K].join('|'); }
