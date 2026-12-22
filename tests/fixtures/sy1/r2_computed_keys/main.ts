// Computed member keys the compiler proves: string literals.
class C {
  ['size'] = 3;
  static ['kind'] = 'static';
  ['run'](n: number): number { return n + this.size }
  get ['twice'](): number { return this.size * 2 }
}
export function probe(): string {
  const c = new C()
  return JSON.stringify([c.run(1), c.twice, C.kind, Object.keys(c)])
}
