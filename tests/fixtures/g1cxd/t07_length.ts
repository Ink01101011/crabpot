class P { x: any; constructor(x: string) { this.x = x } }
function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class D { constructor(a: string, b: number, c = 1) { void a; void b; void c } }
class O { constructor(a?: string) { void a } }
class S extends P { }
export function probe(): string { mk0(D); mk0(O); mk0(S); const cs: any[] = [P, D, O, S]; return cs.map((c) => String(c.length)).join() }
