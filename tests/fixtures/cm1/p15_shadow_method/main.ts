// A member named like a method of the same class: the method before the assignment, the own
// value after it (this.m(), o.m(), and a read of the own value).
class Fmt {
  format() { return 'method' }
  own() { this.format = () => 'own' }
  callIt() { return this.format() }
  readIt() { return typeof this.format }
}
export function probe(): string {
  const o = new Fmt()
  const out = [o.callIt(), o.format(), Object.keys(o)]
  o.own()
  out.push(o.callIt(), o.format(), o.readIt(), Object.keys(o), o.hasOwnProperty('format'))
  return JSON.stringify(out)
}
