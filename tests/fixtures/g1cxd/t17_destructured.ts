function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class D { a: any; constructor({ a }: { a?: string }, b: string) { this.a = String(a) + String(b) } }
export function probe(): string { try { return mk0(D).a } catch (e: any) { return e.name + mk(D, { a: 'q' }).a } }
