function* g(s) { yield* s; }
export function probe() { const s = new Set([3, 1, 3]); let r = 0; for (const x of g(s)) { r = r * 10 + x; if (s.size < 4) s.add(x + 5); } return JSON.stringify([r, [...g(s)]]); }
