// Members assigned and read inside arrows nested in methods (a callback's `this` is lexical).
class Bag {
  constructor(xs: number[]) { this.total = 0; xs.forEach((x) => { this.total += x; this.last = x }) }
  doubled() { return [1, 2].map((k) => k * this.total) }
}
export function probe(): string {
  const o = new Bag([1, 2, 3])
  return JSON.stringify([o.total, o.last, o.doubled(), Object.keys(o)])
}
