const log = [];
function* g() { try { yield 1; yield 2; } finally { log.push('fin'); } }
export async function probe() { for (const x of g()) { await null; log.push(x); break; } const it = g(); for await (const x of it) { log.push(x); break; } log.push('end'); return JSON.stringify(log); }
