class C {
  v: number;
  constructor() { this.v = 1; }
  m(ｓｅｌｆ: number): number {
    return this.v * 10 + ｓｅｌｆ;
  }
  n(): number {
    const ｓｅｌｆ = 5;
    return this.v * 100 + ｓｅｌｆ;
  }
}
export function probe(): string {
  const c = new C();
  return JSON.stringify([c.m(2), c.n()]);
}
