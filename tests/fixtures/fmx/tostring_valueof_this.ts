export function probe(): string {
  const o: any = { v: 1, toString(): string { return 'v' + this.v; } };
  const n: any = { v: 41, valueOf(): number { return this.v; } };
  let r: string;
  try { r = [String(o), '' + o, `${o}`, n + 1].join(','); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
