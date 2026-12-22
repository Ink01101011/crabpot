function none(): string { return 'n'; }
function one(x: number): number { return x; }
function four(a: any, b: any, c: any, d: any): string { return typeof d; }
export function probe(): string {
  const out: string[] = [];
  for (const f of [() => [1, 2].map(none).join(), () => [1, 2].map(one).join(), () => [1].map(four).join(), () => String([3, 1, 2].sort(none as any)), () => [1].map((x: number, i: number, a: number[], extra?: number) => String(extra)).join()]) {
    try { out.push(f()); } catch (e) { out.push('E:' + (e as Error).message); }
  }
  return out.join('|');
}
