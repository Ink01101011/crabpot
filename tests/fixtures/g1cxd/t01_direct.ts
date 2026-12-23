class P { x: any; constructor(x: string) { this.x = x } }
class S extends P { }
export function probe(): string { const o: any = new (P as any)(); const D: any = P; const q = new D(); const s: any = new (S as any)(); return String(o.x) + String(q.x) + String(s.x) }
