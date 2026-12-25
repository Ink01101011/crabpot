const log = [];
function* g(xs) { for (const x of xs) { try { if (x < 0) throw new RangeError('neg ' + x); yield Math.sqrt(x); } catch (e) { yield e.name; continue; } finally { log.push(x); } } }
export function probe() { const r = [...g([4, -1, 9])]; for (const v of g([-5, 16])) { if (v === 'RangeError') break; } return JSON.stringify([r, log]); }
