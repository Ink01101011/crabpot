function show(this: any): string { return 'K' + this.v; }
class K { v = 5; toString: any = show; }
export function probe(): string {
  const k = new K();
  let r: string;
  try { r = [String(k), '' + k, k.toString()].join(','); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
