function* g() { yield ['a', 1]; yield ['b', 2]; }
export function probe() { const m = new Map(g()); const s = new Set(g()); const o = Object.fromEntries(g()); const it = g(); return JSON.stringify([[...m], s.size, o, Array.from(it, (p) => p[0]), Array.from(it).length, Array.from(new Map(g()).keys())]); }
