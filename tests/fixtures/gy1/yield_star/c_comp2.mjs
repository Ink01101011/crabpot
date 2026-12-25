function* v(x) { yield x; return x; }
function* g(a) { const k = [...a.filter((x) => x > 1), yield* v(7)]; const s = new Set(yield* v([1, 1])); const m = { [yield* v('k')]: a.map((x) => [x, k.length]) }; yield [k, s.size, m, a.some((x) => x === s.size), 'ab'.repeat(yield* v(2))]; if (a.length > (yield* v(2)) === true) yield 'gt'; let i = 0; i = (yield* v(3)) - i; const [p, q = 4] = yield* v([1]); yield i + p + q; }
export function probe() { return JSON.stringify([...g([1, 2, 3])]); }
