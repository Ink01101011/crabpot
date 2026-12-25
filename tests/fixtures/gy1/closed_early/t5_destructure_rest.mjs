const log = [];
function* g() { try { yield 1; yield 2; yield 3; } finally { log.push('f'); } }
export function probe() { let a, b; [a, b] = g(); log.push(a, b); const [x, ...y] = g(); log.push(x, y); const [, , , z = 'd'] = g(); log.push(z); const f = ([p, q]) => p + q; log.push(f(g())); [a] = g(); const [] = g(); log.push('e'); return JSON.stringify(log); }
