const log = [];
function* g() { try { yield 1; } finally { log.push('a'); } return 'end'; }
function* h() { const r = yield* g(); log.push(r); try { return 'x'; } finally { log.push('h'); } }
export function probe() { const it = h(); log.push(it.next(), it.next(), it.next()); return JSON.stringify(log); }
