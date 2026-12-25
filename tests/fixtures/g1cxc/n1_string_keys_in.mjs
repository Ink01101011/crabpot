export function probe() {
  const m = new Map(), s = new Set(), o = { a: 1 }, f = Object.freeze({ z: 1 }), n = Object.create(o);
  return ['size' in m, 'get' in m, 'foo' in m, 'add' in s, 'toString' in s, 'a' in o, 'a' in n, 'z' in f, 'y' in f, 'length' in [1], 0 in [1], 1 in [1]].join();
}
