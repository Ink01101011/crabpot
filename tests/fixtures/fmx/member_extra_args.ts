function roles(): string[] { return ['a', 'b']; }
function one(x: number): number { return x * 2; }
const table: Record<string, any> = { roles, one, arrow: () => 'z', lit() { return 'L'; } };
export function probe(): string {
  const out: string[] = [];
  for (const f of [() => table.roles('extra').join(), () => String(table.one(2, 9, 9)), () => table.arrow(1, 2), () => table.lit(1), () => table['roles'](1).length + '', () => String(table.one())]) {
    try { out.push(f()); } catch (e) { out.push('E:' + (e as Error).message); }
  }
  return out.join('|');
}
