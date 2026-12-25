const inner = [2, [3, [4]]];
const deep = (n) => (n ? [n, deep(n - 1)] : []);
export function probe() {
  const src = [1, inner, inner, [], [[]], { a: [5] }, 'xy', null, undefined, 1.5];
  const all = [0, -1, 1, 2, 2.9, 3, NaN, Infinity, '2'].map((d) => src.flat(d));
  const one = src.flat();
  one[1] = 'changed';
  one.push('new');
  inner.push(9);
  const again = [];
  for (let i = 0; i < 3; i++) again.push([[i, [i]], inner].flat(i).length);
  const maps = [1, 2, 3].flatMap((x, i, xs) => (x === 1 ? (xs.push(7), [x, [x]]) : x === 2 ? { x } : []));
  const gone = [1, 2, 3];
  const left = gone.flatMap((x) => (gone.pop(), [x, x]));
  return JSON.stringify([all, one, src.length, again, deep(5).flat(3), deep(4).flat(Infinity), maps, left, gone]);
}
