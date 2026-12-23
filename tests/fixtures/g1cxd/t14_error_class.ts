function mk(C: any, ...a: any[]): any { return new C(...a) }
function mk0(C: any): any { return new C() }
class E2 extends Error { code: any; constructor(msg: string, code: number) { super(msg); this.code = code } }
export function probe(): string { const e = mk0(E2); return JSON.stringify([e.message, String(e.code), e instanceof Error, Object.keys(e)]) }
