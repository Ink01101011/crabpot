// A member written as an int, then a float: printing, ===, JSON.
class Num {
  constructor() { this.n = 1 }
  half() { this.n += 0.5; return this.n }
  back() { this.n -= 0.5; return this.n }
}
export function probe(): string {
  const o = new Num()
  const a = o.half(), b = o.back()
  return JSON.stringify([a, b, b === 1, String(b), `${a}`, o.n / 3, o.n * 1e21])
}
