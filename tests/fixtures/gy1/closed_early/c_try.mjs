const log = [];
function* v(x) { try { yield x; return x; } finally { log.push('v' + x); } }
function* g() { try { const r = yield* v(1); if (r) throw new Error('e' + r); } catch (e) { yield e.message; const z = yield* v(2); yield z; } finally { log.push('g'); } }
export function probe() { for (const k of [1, 2, 3, 4, 9]) { let i = 0; const seen = []; for (const x of g()) { seen.push(x); if (++i === k) break; } log.push(seen); } return JSON.stringify(log); }
