// Object.freeze(this) in the constructor, then a member write in a method (strict TypeError).
class Ice {
  constructor() { this.v = 1; Object.freeze(this) }
  bump() { this.v = 2 }
  add() { this.w = 3 }
}
export function probe(): string {
  const o = new Ice(), out = []
  try { o.bump() } catch (e) { out.push(e instanceof TypeError, e.message) }
  try { o.add() } catch (e) { out.push(e instanceof TypeError, e.message) }
  out.push(o.v, o.w === undefined, Object.keys(o))
  return JSON.stringify(out)
}
