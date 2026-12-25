const log = [];
function* g() { try { yield 1; yield 2; } finally { log.push('f'); } }
function mk(c) { const it = c ? g() : [1, 2]; try { for (const x of it) { if (x === 1) continue; return it; } } finally { log.push('mk'); } }
export function probe() { const it = mk(1); log.push([...it], [...mk(0)]); return JSON.stringify(log); }
