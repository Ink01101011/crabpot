class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number {
    const self = 3;
    const self_ = 40;
    return this.v * 100 + self + self_;
  }
}
export function probe(): string {
  return JSON.stringify([new C(1).n()]);
}
