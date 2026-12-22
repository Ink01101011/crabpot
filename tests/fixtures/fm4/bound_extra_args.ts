function construct(ctx: unknown, value: number): string { return typeof ctx + ':' + value; }
function two(a: number, b: number): string { return typeof a + typeof b; }
export function probe(): string {
  const bound = construct.bind(null, 'c');
  const mapped = [1, 2].map(bound as unknown as (v: number) => string);
  return [mapped.join(','), (two as any).call(null, 1), (two as any).apply(null, [1, 2, 3]), two.bind(null)(1 as any, undefined as any)].join('|');
}
