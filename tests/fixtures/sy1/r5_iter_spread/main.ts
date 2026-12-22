// Spread and Array.from of an iterable instance; each call starts a fresh iterator.
class Range {
  lo: number; hi: number
  constructor(lo: number, hi: number) { this.lo = lo; this.hi = hi }
  *[Symbol.iterator](): Generator<number> { for (let i = this.lo; i < this.hi; i++) yield i }
}
export function probe(): string {
  const r = new Range(2, 5)
  return JSON.stringify([[...r], Array.from(r), Array.from(r, x => x * 2), [...r, ...new Range(0, 2)]])
}
