// Members named like Python or dict attributes: self, cls, keys, items, get, values, _x.
class Names {
  constructor() {
    this.self = 1; this.cls = 2; this.keys = 3; this.items = 4; this.get = 5; this.values = 6
    this._x = 7; this.pop = 8; this.update = 9
  }
  sum() { return this.self + this.cls + this.keys + this.items + this.get + this.values + this._x }
}
export function probe(): string {
  const o = new Names()
  return JSON.stringify([o.sum(), Object.keys(o), '_x' in o, o._x, o.pop, o.update])
}
