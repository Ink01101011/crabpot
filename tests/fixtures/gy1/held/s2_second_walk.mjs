function* g() { yield 1; yield 2; }
export function probe() { const it = g(); const a = [...it]; const b = [...it]; let n = 0; for (const x of it) n += x; const c = g(); for (const x of c) { n += x; break; } return JSON.stringify([a, b, n, [...c], Array.from(c), Array.from(g())]); }
