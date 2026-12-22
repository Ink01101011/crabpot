class K { m() { return 1; } }
export function probe() {
  const k = new K();
  const p = Object.getPrototypeOf(k);
  return [typeof p, p === K, Object.getPrototypeOf(new K()) === p, Object.getPrototypeOf(p) === Object.prototype, Object.getPrototypeOf({}) === Object.prototype, typeof Object.getPrototypeOf([])].join('|');
}
