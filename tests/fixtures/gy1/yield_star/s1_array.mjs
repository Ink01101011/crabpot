function* g(xs) { yield 0; yield* xs; yield 9; }
export function probe() { let n = 0; for (const x of g([1, 2, 3])) n += x; return JSON.stringify([[...g([1, 2])], n, [...g([])]]); }
