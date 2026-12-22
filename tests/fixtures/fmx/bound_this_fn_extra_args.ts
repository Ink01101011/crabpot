function f(this: any): string { return String(this && this.n); }
export function probe(): string {
  const a = { n: 'a' }, b = { n: 'b' };
  const fa = f.bind(a);
  const s = new Set<any>([fa, fa, f.bind(a)]);
  return [fa === fa, f.bind(a) === f.bind(a), s.size, fa.call(b), fa.bind(b)(), ([1].map(fa, b) as any).join()].join(',');
}
