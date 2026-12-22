export function probe(): string {
  const o: any = { a: { v: 2, toJSON(): number { return this.v; } } };
  let r: string;
  try { r = JSON.stringify(o); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
