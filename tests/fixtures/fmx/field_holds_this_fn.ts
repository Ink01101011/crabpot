function helper(this: any): string { return this === undefined ? 'undef' : String(this.v); }
class K {
  v = 3;
  h: any = helper;
  run(): string { return this.h(); }
}
export function probe(): string {
  const k = new K();
  let r: string;
  try { r = k.run() + ',' + k.h(); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
