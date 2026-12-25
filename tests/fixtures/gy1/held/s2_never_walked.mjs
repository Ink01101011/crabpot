let ran = 0;
function* g(a = ran += 100) { ran++; yield a; }
export function probe() { const it = g(1); g(2); const list = [g(3), g(4)]; const r = [ran, typeof it, !!it, !it, it ? 1 : 2, list.length]; const d = g(); r.push(ran); for (const x of d) r.push(x); r.push(ran); return JSON.stringify(r); }
