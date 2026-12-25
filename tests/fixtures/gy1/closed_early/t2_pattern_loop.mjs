const log = [];
function* p() { try { yield [1, [2]]; yield [3, [4]]; } finally { log.push('p'); } }
function* o() { try { yield { a: 1, b: { c: 2 } }; yield { a: 3 }; } finally { log.push('o'); } }
export function probe() { for (const [a, [b]] of p()) { log.push(a + b); break; } for (const [a, b = 5, ...r] of p()) { log.push(a, b, r); break; } for (const { a, ...rest } of o()) { log.push(a, rest); break; } for (const [, x] of p()) log.push(x); for (const [i, v] of [7, 8].entries()) { log.push(i + v); } for (const [k, v] of new Map([[1, 2]])) { log.push(k, v); break; } var z; for (z of p()) { break; } log.push(z); for (var y of p()) { } log.push(y); return JSON.stringify(log); }
