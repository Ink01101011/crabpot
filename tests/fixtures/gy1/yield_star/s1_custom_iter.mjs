function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
function* g(o) { const r = yield* o; yield r; }
export function probe() { const log = []; const o = { [Symbol.iterator]() { let i = 0; return { next() { i++; return i > 2 ? { done: true, value: 'R' } : { done: false, value: i }; }, return() { log.push('ret'); return {}; } }; } }; for (const x of g(o)) { log.push(x); break; } return JSON.stringify([log, [...g(o)]]); }
