const pick = <T,>(a: T, b?: T): string => typeof a + typeof b;
function outer(): string {
  const local = (x: number, y: number, z: number): string => [typeof x, typeof y, typeof z].join('/');
  const fwd = local as unknown as (x: number) => string;
  return [local(1, 2, 3), fwd(1), (local as any)()].join(';');
}
class K { m = (a: number, b: number): string => typeof a + ':' + typeof b; }
export function probe(): string {
  const p = pick as unknown as () => string;
  const k = new K();
  const holder: { f: (a: number, b: number) => string } = { f: (a, b) => typeof a + typeof b };
  return [p(), outer(), (k.m as any)(1), (holder.f as any)(), [1].map((v, i, arr) => typeof arr).join('')].join('|');
}
