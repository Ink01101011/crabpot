const log = [];
function* g() { try { try { yield 1; } finally { log.push('a'); } try { yield 2; } catch (e) { log.push('no'); } } finally { log.push('b'); for (const k of [1, 2]) { if (k === 2) break; log.push(k); } const f = () => { return 1; }; log.push(f()); } }
export function probe() { for (const x of g()) if (x === 1) break; for (const x of g()) if (x === 2) break; log.push([...g()]); return JSON.stringify(log); }
