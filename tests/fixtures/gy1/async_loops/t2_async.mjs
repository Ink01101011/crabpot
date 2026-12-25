const log = [];
function* g(n) { try { yield n; yield n + 1; } finally { log.push('fin' + n); } }
async function* ag() { for (const x of g(1)) yield x; yield* g(5); }
async function f(it) { for (const x of it) { await null; if (x > 0) return x; } }
export async function probe() { for await (const x of ag()) { log.push(x); if (x === 2) break; } for await (const x of ag()) { log.push(x); if (x === 5) break; } log.push(await f(g(3))); for await (const x of g(7)) { log.push(x); break; } for await (const x of g(8)) log.push(x); try { for await (const x of g(9)) throw new Error('z'); } catch (e) { log.push(e.message); } log.push('end'); return JSON.stringify(log); }
