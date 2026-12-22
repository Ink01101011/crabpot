// A member that shadows a method holds a string: this.m() is Node's TypeError.
class Fmt {
  format() { return 'method' }
  own() { this.format = 'x' }
  callIt() { return this.format() }
  readIt() { return this.format }
}
export function probe(): string {
  const o = new Fmt(), out = []
  o.own()
  out.push(o.readIt())
  try { out.push(o.callIt()) } catch (e) { out.push(e instanceof TypeError, e.message) }
  return JSON.stringify(out)
}
