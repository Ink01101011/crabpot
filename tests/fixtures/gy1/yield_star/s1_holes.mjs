function* g(xs) { yield* xs; }
export function probe() { const a = [1, , 3]; return JSON.stringify([[...g(a)].map((x) => x === undefined), [...g(a)].length]); }
