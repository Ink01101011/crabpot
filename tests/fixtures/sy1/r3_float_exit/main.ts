// Floats through private and static fields: an integral float leaves as an integer (FX4).
class Acc {
  static total = 0.5
  #v = 1.5
  #n = 0
  bump(): number { this.#v += 0.5; this.#n++; Acc.total += 0.5; return this.#v }
  get v(): number { return this.#v }
  pair(): number[] { return [this.#v, this.#n, Acc.total] }
}
export function probe(): string {
  const a = new Acc()
  const first = a.bump()
  return JSON.stringify([first, a.v, a.pair(), String(a.v), a.v / 4])
}
