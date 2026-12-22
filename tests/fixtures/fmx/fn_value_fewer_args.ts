function two(a: number, b: number): string { return typeof a + typeof b; }
const expr = function (a: number, b: number): string { return typeof a + typeof b; };
class C { m(a: number, b: number): string { return typeof a + typeof b; } static s(a: number): string { return typeof a; } }
export function probe(): string {
  const f = two as unknown as (a: number) => string;
  const g = expr as unknown as () => string;
  const c = new C();
  const m = c.m as unknown as (a: number) => string;
  return [f(1), g(), m.call(c, 1), (C.s as any)(), [5].map(two as any).join('')].join('|');
}
