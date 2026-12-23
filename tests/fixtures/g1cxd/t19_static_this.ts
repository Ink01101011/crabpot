function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class A { v: any; constructor(v: string) { this.v = v } static a(): any { return mk0(this) } static b(): any { const C: any = this; return new C() } }
export function probe(): string { return String(A.a().v) + String(A.b().v) }
