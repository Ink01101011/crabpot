function* g(o) { o.n++; yield o; o.n += 10; yield o; const copy = o; o = { n: -1 }; yield copy; yield o; }
export function probe() { const s = { n: 0 }; const seen = []; const it = g(s); for (const o of it) { seen.push(o.n); o.n *= 2; } return JSON.stringify([seen, s]); }
