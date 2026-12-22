// `in` before and after the first assignment, after `= undefined`, and for a method.
class Lazy {
  constructor() { this.seen = false }
  fill() { this.v = 1 }
  clear() { this.v = undefined }
}
export function probe(): string {
  const o = new Lazy()
  const out = ['v' in o, 'fill' in o, Object.keys(o)]
  o.fill()
  out.push('v' in o, Object.keys(o))
  o.clear()
  out.push('v' in o, Object.keys(o), o.v === undefined)
  return JSON.stringify(out)
}
