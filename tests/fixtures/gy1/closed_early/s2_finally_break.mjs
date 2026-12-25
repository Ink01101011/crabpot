const log = [];
function* g(name) { try { yield 1; yield 2; yield 3; } finally { log.push('fin ' + name); } }
function first(it) { for (const x of it) { return x + log.length * 100; } }
export function probe() { for (const x of g('a')) { log.push(x); if (x === 2) break; } log.push('after'); const it = g('b'); for (const x of it) { log.push(x); break; } log.push('after b'); log.push([...it].length); log.push(first(g('c'))); log.push('after c'); try { for (const x of g('d')) { throw new Error('boom' + x); } } catch (e) { log.push(e.message); } log.push('after d'); for (const x of g('e')) { log.push(x); } log.push('end'); return JSON.stringify(log); }
