function* v(x) { yield x; return x; }
function* g(a) { yield a.includes(yield* v(2)); yield a.indexOf(yield* v(3)); yield a.join(yield* v('-')); yield a.slice(yield* v(1)).map((x) => x * 2); yield a.concat(yield* v([9])); yield a.map((x) => x + 1).includes(yield* v(4)); yield Math.max(...(yield* v([5, 6]))); yield Object.keys(yield* v({ z: 1 })); }
export function probe() { return JSON.stringify([...g([1, 2, 3])]); }
