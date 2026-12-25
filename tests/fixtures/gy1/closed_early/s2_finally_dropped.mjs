const log = [];
function* g(name) { try { yield 1; yield 2; } finally { log.push('fin ' + name); } }
function once() { const it = g('held'); return it.next().value; }
export function probe() { log.push(once()); g('never'); const u = g('unused'); log.push(typeof u, u ? 'T' : 'F'); log.push('end'); return JSON.stringify(log); }
