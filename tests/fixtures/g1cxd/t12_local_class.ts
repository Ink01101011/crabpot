function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
export function probe(): string { const out: string[] = []; for (const n of [1, 2]) { class L { x: any; n: number; constructor(x: string) { this.x = x; this.n = n } } out.push(String(mk0(L).x) + mk0(L).n + mk(L, 'z').x) } return out.join() }
