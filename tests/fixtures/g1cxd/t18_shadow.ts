class P { x: any; constructor(x: string) { this.x = x } }
function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
function g(P: any): any { return new P() }
class Z { z = 4 }
export function probe(): string { return String(g(Z).z) + String(g(P).x) + new P('k').x }
