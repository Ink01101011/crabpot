class P { x: any; constructor(x: string) { this.x = x } }
function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class S extends P { y: number; constructor(y: number) { super(String(y)); this.y = y } }
export function probe(): string { const o = mk0(S); return String(o.x) + String(o.y) }
