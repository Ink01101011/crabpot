class C { constructor(n) { this.n = n; } *[Symbol.iterator]() { yield this.n; yield this.n + 1; } *twice() { yield* this; yield* this; return 'done'; } *all() { const r = yield* this.twice(); yield r; } }
export function probe() { const c = new C(4); return JSON.stringify([[...c.all()], [...c.twice()]]); }
