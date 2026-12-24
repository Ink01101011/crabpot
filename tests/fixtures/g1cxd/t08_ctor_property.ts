class N { v: any; constructor(v: string) { this.v = v } fresh(): any { return new (this.constructor as any)() } static of(): any { return new (this as any)() } }
class M extends N { }
export function probe(): string { const a: any = new M('1').fresh(); return String(new N('1').fresh().v) + String(N.of().v) + String(a.v) + String(a instanceof M) }
