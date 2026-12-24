function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class P { n: number; s: number; constructor(n: number, s: string) { this.n = n + 1; this.s = (s as any) === undefined ? 0 : s.length } }
export function probe(): string { const o = mk0(P); const p = mk(P, 1); const q = mk(P, 1, 'abc'); return [o.n, o.s, p.n, p.s, q.n, q.s].map(String).join() }
