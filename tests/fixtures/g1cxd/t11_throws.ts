function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class P { n: number; constructor(s: string) { this.n = s.length } }
export function probe(): string { try { mk0(P); return 'no' } catch (e: any) { return e.name + ': ' + e.message } }
