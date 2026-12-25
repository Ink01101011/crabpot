const log = [];
function* g(xs) { for (const x of xs) { try { if (x === 2) continue; if (x === 4) return 'early'; yield x; } finally { log.push('f' + x); } } }
function* h() { log.push(yield* g([1, 2, 3, 4, 5])); }
export function probe() { log.push([...h()]); return JSON.stringify(log); }
