function* v(o) { o.n = 5; yield 'v'; return o.n; }
function* g() { const o = { n: 1 }; let k = 2; const r = [o.n, k, yield* v(o), o.n, k]; k = 3; yield r; yield o.n + (yield* v(o)) * k; }
export function probe() { return JSON.stringify([...g()]); }
