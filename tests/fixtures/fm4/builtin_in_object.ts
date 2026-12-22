const table: Record<string, (v: unknown) => unknown> = { n: Number, s: String, b: Boolean };
export function probe(): string {
  return [(table.n('3') as number) + 1, table['s'](4), table.b(0), table.n === Number].join(',');
}
