const log = [];
function* g() { try { yield 1; yield 2; } catch (e) { log.push('never ' + e); } log.push('done'); }
export function probe() { for (const x of g()) break; const it = g(); for (const x of it) { log.push(x); break; } log.push([...it].length, [...g()].length); return JSON.stringify(log); }
