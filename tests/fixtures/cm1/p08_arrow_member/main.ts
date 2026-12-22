// An arrow-valued member called as `this.f()` and `o.f()`: its `this` is lexical.
class Counter {
  constructor() { this.n = 10; this.f = (k: number) => this.n + k }
  viaThis() { return this.f(1) }
}
export function probe(): string {
  const c = new Counter()
  const g = c.f
  return JSON.stringify([c.viaThis(), c.f(2), g(3), typeof c.f])
}
