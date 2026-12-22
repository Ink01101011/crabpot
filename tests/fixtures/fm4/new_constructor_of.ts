class K { v: number; constructor(v?: number) { this.v = v ?? 9; } }
export function probe(): string {
  const d = new Date(5);
  const e = new (d.constructor as DateConstructor)(7);
  const k = new K(2);
  const j = new (k.constructor as typeof K)();
  return [e.getTime(), new Date(7).getTime(), e instanceof Date, j.v, j instanceof K, e === d].join(',');
}
