export function probe() { const a = [...g(2)]; function* g(n) { yield n; yield* tail(); } function* tail() { yield 'end'; } return JSON.stringify([a, typeof g, g.name, g.length]); }
