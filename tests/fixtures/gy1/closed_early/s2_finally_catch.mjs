const log = [];
function* g(k) { try { yield 1; if (k) throw new Error('in'); yield 2; } catch (e) { log.push('caught ' + e.message); yield 'c'; } finally { log.push('fin'); } yield 'tail'; }
export function probe() { log.push([...g(0)], [...g(1)]); for (const x of g(1)) { if (x === 'c') break; } for (const x of g(0)) break; for (const x of g(0)) if (x === 'tail') break; return JSON.stringify(log); }
