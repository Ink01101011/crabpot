function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class D { a: any; b: number; constructor(a: string, b = 5) { this.a = a; this.b = b } }
class R { a: any; r: string[]; constructor(a: string, ...r: string[]) { this.a = a; this.r = r } }
export function probe(): string { const o = mk0(D), p = mk(D, 'x', undefined), r = mk0(R), q = mk(R, 'a', 'b', 'c'); return [String(o.a), o.b, p.a, p.b, String(r.a), r.r.length, q.a, q.r.join('')].join('|') }
