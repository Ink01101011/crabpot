function* inner(n) { yield n; if (n > 1) return 'big'; yield n + 1; }
function* outer(n) { const r = yield* inner(n); yield r === undefined ? 'none' : r + '!'; }
export function probe() { return JSON.stringify([[...outer(1)], [...outer(5)]]); }
