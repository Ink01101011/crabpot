type Fn = (a: number) => unknown;
class P { x: number; constructor(x: number) { this.x = x } }
function mk(C: Fn, a: number): unknown { return C(a) }
function anyCall(C: any): unknown { return C(1) }
const t = (f: () => unknown): string => { try { return typeof f() } catch (e: any) { return e.name + ": " + e.message } };
export function probe(): string { return [t(() => mk(P as unknown as Fn, 1)), t(() => anyCall(P)), t(() => mk((a: number) => a, 1))].join("|") }
