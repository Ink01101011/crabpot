function* one(v) { yield 'y' + v; return v; }
function* g() { const o = { a: yield* one(1), b: (yield* one(2)) + (yield* one(3)) }; let t = 10; t += yield* one(4); if ((yield* one(0)) || t > 13) yield o.a + o.b + t; return yield* one(8); }
function* top() { const r = yield* g(); yield 'ret' + r; }
export function probe() { return JSON.stringify([...top()]); }
