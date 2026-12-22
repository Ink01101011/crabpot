function* gen() { yield 1; yield 2; yield 3; }
export function probe() {
  const o = { [Symbol.iterator]: gen };
  const [a, ...rest] = o;
  const p = new Proxy([4, 5, 6], {});
  const [b, ...more] = p;
  const box = { inner: o };
  const { inner: [c, d] } = box;
  let x, y;
  [x, y = 9] = o;
  return [a, JSON.stringify(rest), b, JSON.stringify(more), c, d, x, y].join("|");
}
