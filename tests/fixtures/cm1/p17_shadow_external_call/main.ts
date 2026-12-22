// A member that shadows a method holds a string; called from outside as o.format().
class Fmt {
  format() { return 'method' }
  own() { this.format = 'x' }
}
export function probe(): string {
  const o = new Fmt(), out = []
  o.own()
  try { out.push(o.format()) } catch (e) { out.push(e instanceof TypeError, e.message) }
  return JSON.stringify(out)
}
