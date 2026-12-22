const o: any = { k: 1, m(a: number): string { return this.k + ':' + a; }, z(): string { return 'z' + this.k; } };
export function probe(): string {
  const out: string[] = [];
  for (const f of [() => o.m(), () => o.m(1, 2), () => o.z(1, 2), () => o['z'](1), () => o.z.call(o, 1)]) {
    try { out.push(f()); } catch (e) { out.push('E:' + (e as Error).message); }
  }
  return out.join('|');
}
