// Members assigned on two different constructor paths: own keys follow each instance's
// assignment order, as JS's own properties do (keys, entries, values, spread, Object.assign).
class Pair {
  constructor(first: boolean) {
    if (first) { this.x = 1; this.y = 2 } else { this.y = 2; this.x = 1 }
  }
}
export function probe(): string {
  const a = new Pair(true), b = new Pair(false)
  return JSON.stringify([Object.keys(a), Object.keys(b), Object.entries(b), Object.values(b),
    { ...b }, Object.assign({}, a)])
}
