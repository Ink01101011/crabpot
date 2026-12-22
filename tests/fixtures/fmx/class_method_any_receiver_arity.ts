class K { v = 2; m(a: number): number { return this.v + a; } z(): number { return this.v; } }
export function probe(): string {
  const k = new K();
  const out: string[] = [];
  const hz: any = k.z, hm: any = k.m;
  for (const f of [() => String(k.z(1 as never)), () => String(hz.call(k, 5, 6)), () => String(hm.call(k)), () => String(hm.call(k, 1, 2)), () => String((k as any).z(1, 2)), () => String((k as any).m())]) {
    try { out.push(f()); } catch (e) { out.push('E:' + (e as Error).message); }
  }
  return out.join('|');
}
