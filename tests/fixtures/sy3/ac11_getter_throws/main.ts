export function probe(): string {
  const o: any = { get x(): number { throw new RangeError('nope'); } };
  try { return String(o.x); } catch (e: any) { return e.name + ': ' + e.message; }
}
