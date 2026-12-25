const log = [];
function* leaf(n) { try { yield n; yield n; } catch (e) { log.push('never'); } finally { log.push('L' + n); } }
function* tree(d) { try { yield* leaf(d); if (d) yield* tree(d - 1); } finally { log.push('T' + d); } }
export function probe() { let c = 0; for (const x of tree(3)) if (++c === 5) break; return JSON.stringify(log); }
