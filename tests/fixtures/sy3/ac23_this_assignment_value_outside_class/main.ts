function f(this: any): unknown { return (this.c = 1); }
function g(this: any, v: number): unknown { return (this.n += v); }
export function probe(): string {
  const o: any = { n: 1, f, g };
  let err = '';
  try { (f as any)(); } catch (e: any) { err = e.name + ': ' + e.message; }
  return JSON.stringify([o.f(), o.c, o.g(4), o.g(1), o.n, err]);
}
