class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number {
    const self = new C(9);
    return this.v * 100 + self.v;
  }
}
export function probe(): string {
  return JSON.stringify([new C(1).n()]);
}
