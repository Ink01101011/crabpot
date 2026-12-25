const log = [];
function* g() { try { yield 1; yield 2; } finally { log.push('fin'); throw new Error('from finally'); } }
function T(f) { try { return f(); } catch (e) { return e.message; } }
export function probe() { log.push(T(() => { for (const x of g()) break; return 'no error'; })); log.push(T(() => { for (const x of g()) return 'returned'; })); log.push(T(() => { for (const x of g()) throw new Error('body'); })); log.push(T(() => { const [a] = g(); return a; })); log.push(T(() => { const [a, b, c] = g(); return a; })); log.push(T(() => [...g()].length)); return JSON.stringify(log); }
