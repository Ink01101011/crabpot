export class K {
  v: number;
  constructor(v: number) {
    this.v = v;
  }
}
export function fail(v: number): any {
  throw new K(v);
}
export function isK(x: any): boolean {
  return x instanceof K;
}
export function guard(f: () => any): any {
  try {
    return f();
  } catch (e: any) {
    return typeof e + ':' + (e?.message ?? String(e));
  }
}
