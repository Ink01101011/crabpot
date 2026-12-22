function two(a: number, b: number): string { return String(a) + String(b); }
function zero(): string { return '0'; }
export function probe(): string {
  const g: any = two, z: any = zero;
  const fs: any[] = [two, zero];
  const out: string[] = [];
  for (const f of [() => g(1), () => g(1, 2, 3), () => z(1), () => fs[1](1, 2), () => fs[0](1), () => [g].map((h: any) => h(5))[0]]) {
    try { out.push(f()); } catch (e) { out.push('E:' + (e as Error).message); }
  }
  return out.join('|');
}
