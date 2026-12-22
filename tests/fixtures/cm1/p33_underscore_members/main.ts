// `_`-prefixed members are visible to reflective reads once assigned, and `in`.
class Priv {
  constructor() { this._a = 1 }
  later() { this._b = 2 }
}
export function probe(): string {
  const o = new Priv()
  const out = [Object.keys(o), '_b' in o]
  o.later()
  out.push(Object.keys(o), '_b' in o, { ...o })
  return JSON.stringify(out)
}
