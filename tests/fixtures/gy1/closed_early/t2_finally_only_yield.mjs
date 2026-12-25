const log = [];
function* g(k) { try { log.push('t'); if (k) throw new Error('E'); } finally { yield 'f'; log.push('rest'); } }
function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() { log.push([...g(0)]); log.push(T(() => [...g(1)])); for (const x of g(1)) { break; } return JSON.stringify(log); }
