const log = [];
function* g(n) { try { for (let i = 0; i < n; i++) yield i; } finally { log.push('f' + n); } }
export function probe() { outer: for (const a of g(3)) { for (const b of g(4)) { if (b === 1) continue outer; if (a === 1) break outer; log.push(a * 10 + b); } } let x; for (x of g(2)) { if (x === 0) continue; break; } log.push(x); for (const [p, q] of pairs()) { log.push(p + q); break; } return JSON.stringify(log); }
function* pairs() { try { yield [1, 2]; yield [3, 4]; } finally { log.push('pairs'); } }
