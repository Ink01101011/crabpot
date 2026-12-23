export function probe(): string {
  let n = 0;
  const o: any = Object.freeze({ get x() { return n; }, set x(v: number) { n = v; } });
  o.x = 7;
  let err = '';
  try { o.y = 1; } catch (e: any) { err = e.name; }
  return JSON.stringify([o.x, n, err, Object.isFrozen(o)]);
}
