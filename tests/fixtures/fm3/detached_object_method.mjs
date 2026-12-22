const o = { v: 3, get2() { return 2; }, getv() { return this.v; } };
export function probe() {
  const { get2, getv } = o;
  let r;
  try { r = getv(); } catch (e) { r = e.constructor.name + ': ' + e.message; }
  return [get2(), r].join('|');
}
