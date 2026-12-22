class B extends Error {
  _v = 0
  set v(x: number) { this._v = x * 2 }
  get v(): number { return this._v }
}
class S extends B { constructor() { super(); this.v = 4 } }
export function probe(): string {
  const s = new S()
  s.v = s.v + 1
  return JSON.stringify([s.v, Object.keys(s)])
}
