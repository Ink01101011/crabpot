function* g(xs) { yield* xs; yield xs.length; }
export function probe() { const xs = [1, 2, 3]; const out = []; for (const x of g(xs)) { out.push(x); if (x === 1) xs.push(4); if (x === 2) xs.pop(); } return JSON.stringify([out, xs]); }
