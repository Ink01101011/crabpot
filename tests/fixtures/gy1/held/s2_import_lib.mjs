export function* gen(n) { yield n; yield n + 1; }
export function* pairs() { yield* [[1, 2]]; }
