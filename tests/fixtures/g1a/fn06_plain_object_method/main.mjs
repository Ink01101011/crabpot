const o = {
  test(a, b) {
    return a + b;
  },
};
export function probe() {
  return `${o.test(1, 2)} ${o.test(5, 6, 7)}`;
}
