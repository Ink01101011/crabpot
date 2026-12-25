const log = [];
function* g() { try { yield 1; yield 2; yield 3; } finally { log.push('fin'); } }
export function probe() { const [a, b] = g(); log.push(a + b); const it = g(); const [c, ...rest] = it; log.push(c, rest); const [d = 5, , e] = g(); log.push(d, e); let x, y; const k = g(); [x, y] = k; log.push(x + y, [...k]); const f = ([p, q]) => p * 10 + q; log.push(f(g())); const [z, [w] = [8]] = (function* () { yield 1; })(); log.push(z, w); return JSON.stringify(log); }
