function* walk(t) { if (!t) return; yield* walk(t.l); yield t.v; yield* walk(t.r); }
export function probe() { const t = { v: 4, l: { v: 2, l: { v: 1 }, r: { v: 3 } }, r: { v: 6 } }; let s = ''; for (const v of walk(t)) { s += v; if (v === 4) break; } return JSON.stringify([[...walk(t)], s]); }
