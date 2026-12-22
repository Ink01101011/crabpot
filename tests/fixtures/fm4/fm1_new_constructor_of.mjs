class K { v; constructor(v) { this.v = v; } }
export function probe() {
  const d = new Date(5);
  const e = new (d.constructor)(0);
  const k = new (new K(1).constructor)(2);
  return [e.getTime(), e instanceof Date, k.v, k instanceof K].join(',');
}
