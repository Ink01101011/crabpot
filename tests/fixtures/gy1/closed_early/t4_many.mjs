const log = [];
function* g(n) { let made = 0; try { while (made < n) { made++; yield made; } } finally { log.push(n + ':' + made); } }
export function probe() { const its = []; for (let k = 2; k < 6; k++) its.push(g(k)); for (const it of its) { for (const x of it) { if (x === 2) break; } } for (let i = 0; i < 3; i++) for (const x of g(9)) if (x > i) break; return JSON.stringify([log, its.map((it) => it.next().done)]); }
