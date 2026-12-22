// A setter without a getter: reading it is undefined; the setter runs on every write.
class Gen {
  counter = 0
  set count(value: number) { this.counter = value * 2 }
}
export function probe(): string {
  const g = new Gen()
  g.count = 4
  return JSON.stringify([g.counter, String(g.count), Object.keys(g), 'count' in g])
}
