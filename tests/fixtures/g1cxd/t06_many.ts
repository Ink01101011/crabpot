class P { x: any; constructor(x: string) { this.x = x } }
function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
export function probe(): string { return mk(P, 'a', 'b', 'c').x }
