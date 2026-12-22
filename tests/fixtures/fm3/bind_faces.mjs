function add(a, b, c) { return this.base + a + b + c; }
export function probe() {
  const b1 = add.bind({ base: 100 }, 1);
  const b2 = b1.bind({ base: 0 }, 2);
  return [b1.name, b1.length, b2.name, b2.length, b2(3), typeof b1, b1 === b1, add.bind(null) === add.bind(null), String(b1)].join(',');
}
