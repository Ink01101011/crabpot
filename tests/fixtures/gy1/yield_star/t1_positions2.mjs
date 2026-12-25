const log = [];
function* v(x) { log.push('s' + x); yield x; log.push('e' + x); return x; }
function* g(c) {
  const e = c ? yield* v(4) : yield* v(5);
  const h = [yield* v(8), ...(yield* arr())].map((x) => x + 1);
  const i = Math.max(yield* v(9), yield* v(10));
  const o = { x: 1 }; o['y'] = yield* v(12); o.x = o.x + (yield* v(11));
  let n = 0; n += yield* v(3); n = n * (yield* v(2)) - (yield* v(1));
  const q = (yield* arr()).filter((x) => x > 20).length;
  if (!(yield* v(0))) { yield -(yield* v(13)); }
  throwIt(yield* v(14));
  yield JSON.stringify([e, h, i, o, n, q]);
  return (yield* v(1)) === 1 ? 'one' : 'other';
}
function throwIt(x) { log.push('t' + x); }
function* arr() { yield 'arr'; return [20, 30]; }
export function probe() { return JSON.stringify([[...g(true)], [...g(false)], log.length, log.join()]); }
