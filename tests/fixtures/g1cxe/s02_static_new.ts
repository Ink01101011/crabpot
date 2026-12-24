class P { v: number; constructor(v: number) { this.v = v; } static make(): any { const g = () => new this(3); return g(); } static all(): any { return [1, 2].map((n) => { const p = new this(n); return p.v; }); } }
class Q extends P { }
export function probe(): string { const q = Q.make(); return [P.make().v, q.v, q instanceof Q, P.all().join(), Q.all().join()].join("|"); }
