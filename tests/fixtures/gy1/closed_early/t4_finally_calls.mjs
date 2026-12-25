const log = [];
function* a() { try { yield 1; } finally { for (const x of b()) { log.push('in' + x); break; } } }
function* b() { try { yield 5; yield 6; } finally { log.push('b'); } }
export function probe() { for (const x of a()) break; log.push([...a()]); const t = a(); t.next(); log.push(t.next()); return JSON.stringify(log); }
