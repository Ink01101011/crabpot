function helper(this: any): string { return this === undefined ? 'undef' : String(this.v); }
class K {
  v = 6;
  h: any = helper;
  g: any = undefined;
  run(): string { return [this.h?.(), this.g?.()].join(','); }
}
export function probe(): string {
  let r: string;
  try { r = new K().run(); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
