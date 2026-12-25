function* v(x) { yield x; return x; }
function* g() { const f = `${yield* v(6)}-${yield* v(7)}`; yield f; }
export function probe() { return JSON.stringify([...g()]); }
