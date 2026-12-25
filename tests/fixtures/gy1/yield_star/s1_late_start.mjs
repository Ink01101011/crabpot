function* g(xs) { yield 'a'; yield* xs; }
export function probe() { const xs = [1]; const out = []; for (const x of g(xs)) { if (x === 'a') xs.unshift(0); out.push(x); } return JSON.stringify(out); }
