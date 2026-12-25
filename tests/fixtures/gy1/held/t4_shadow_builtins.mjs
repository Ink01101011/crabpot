class Set { *[Symbol.iterator]() { yield 'mine'; } }
function* g(Map) { yield* new Set(); yield* Map; }
export function probe() { const Array = [1]; const it = g(Array); return JSON.stringify([[...it], [...it]]); }
