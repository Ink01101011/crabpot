// String(), a template literal and `+` with an instance whose class declares toString, and
// whose member the method reads is assigned in the constructor.
class Ver {
  constructor(v: string) { this.v = v }
  toString() { return 'v' + this.v }
}
export function probe(): string {
  const o = new Ver('1')
  return JSON.stringify([String(o), `${o}`, o + '!', '' + o])
}
