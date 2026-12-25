const log = [];
function* p() { try { yield null; yield 1; } finally { log.push('p'); } }
function T(f) { try { return f(); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() { log.push(T(() => { for (const { a } of p()) log.push('x'); })); log.push(T(() => { const [{ q } = {}] = p(); })); return JSON.stringify(log); }
