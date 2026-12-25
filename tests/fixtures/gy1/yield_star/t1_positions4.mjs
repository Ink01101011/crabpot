function* v(x) { yield x; return x; }
function* g() { let i = 0; while ((yield* v(i)) < 2) { i++; } for (const x of yield* v([7])) yield x; const o = {x: 1}; o.x += yield* v(3); yield o.x; switch (yield* v(1)) { case 1: yield 'sw'; } }
export function probe() { return JSON.stringify([...g()]); }
