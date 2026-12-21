class C {
  v: number;
  constructor() { this.v = 1; }
  n(): number {
    const self = 5;
    return this.v * 100 + self;
  }
  m(self: number): number {
    return this.v * 10 + self;
  }
}
export function probe(): string {
  const c = new C();
  return JSON.stringify([c.n(), c.m(2)]);
}
