// Object.keys order with a declare field written after the ordinary fields; spread and entries.
class Rec {
  declare first?: string
  a = 1
  declare last?: string
  b = 2
  fill(): void { this.last = 'L'; this.first = 'F' }
}
export function probe(): string {
  const r = new Rec()
  const before = Object.keys(r).join(',')
  r.fill()
  return JSON.stringify([before, Object.keys(r).join(','), Object.entries(r), { ...r }])
}
