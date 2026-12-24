class C { static make(x: any) { return ['s', x]; } constructor(f: any) { if (f) this.make = f; } call(x: any) { return this.make(x); } }
class D extends C { over(x: any) { this.make = (y: any) => ['o', x, y]; return this; } }
export function u(o: any) { return o.make === undefined ? 'u' : typeof o.make; }
export function probe(): string { const c: any = new C((x: any) => ['i', x]); const d = new D(null); const before = u(d); d.over(1); return JSON.stringify([C.make(1), c.make(2), c.call(3), before, D.make(4), (d as any).make(5), d.call(6), u(c), u(C), 'make' in new D(null), Object.keys(c)]); }
