class K { d: number; constructor(d: number) { this.d = d; } kind() { return (this.constructor as any).name; } same() { return this.constructor === K; } }
class L extends K { }
export function probe() { const k = new K(1); const l = new L(2); return [k.kind(), l.kind(), k.same(), l.same(), typeof (l as any).constructor].join('|'); }
