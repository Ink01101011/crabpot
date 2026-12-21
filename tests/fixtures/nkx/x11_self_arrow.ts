class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number {
    const f = (k: number): number => { const self = k * 2; return this.v * 100 + self; };
    const g = (self: number): number => self + this.v;
    return f(3) + g(10);
  }
}
export function probe(): string {
  return JSON.stringify([new C(1).n()]);
}
