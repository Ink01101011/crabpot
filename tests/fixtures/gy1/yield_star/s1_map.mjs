function* g(s) { yield* s; }
export function probe() { const m = new Map([['a', 1], ['b', 2]]); const o = []; for (const [k, v] of g(m)) o.push(k + v); const e = [...g(m)]; e[0][1] = 7; return JSON.stringify([o, e, m.get('a'), Array.isArray(e[0]), [...g(m.keys())], [...g(m.entries())]]); }
