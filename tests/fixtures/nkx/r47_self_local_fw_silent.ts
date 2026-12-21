class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number {
    const ｓｅｌｆ = new C(9);
    return this.v * 100 + ｓｅｌｆ.v;
  }
}
export function probe(): string {
  return JSON.stringify([new C(1).n()]);
}
