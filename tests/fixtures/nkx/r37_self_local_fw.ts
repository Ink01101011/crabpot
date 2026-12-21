class C {
  v: number;
  constructor() { this.v = 1; }
  n(): number {
    const ｓｅｌｆ = 5;
    return this.v * 100 + ｓｅｌｆ;
  }
}
export function probe(): string {
  return JSON.stringify([new C().n()]);
}
