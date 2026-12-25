function* g() { yield 1; yield 2; }
export function probe() { const it = g(); const o = { it, list: [it, g()] }; const c = { ...o }; const d = [...o.list]; const r = []; for (const x of c.it) { r.push(x); break; } r.push([...d[0]], [...d[1]], c.it === it, d.includes(it), d.indexOf(it)); return JSON.stringify(r); }
