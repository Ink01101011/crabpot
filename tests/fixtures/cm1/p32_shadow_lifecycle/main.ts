// A member named like a method: the method before the assignment, the own arrow after it.
class Fmt {
  format() { return 'method' }
  own() { this.format = () => 'own' }
  callIt() { return this.format() }
  readIt() { return typeof this.format }
}
export function probe(): string {
  const o = new Fmt()
  const out = [o.callIt(), o.format(), Object.keys(o), 'format' in o]
  o.own()
  out.push(o.callIt(), o.format(), o.readIt(), Object.keys(o))
  return JSON.stringify(out)
}
