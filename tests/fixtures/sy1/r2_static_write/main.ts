// Writes to static fields: from a static method, an instance method, compound and update forms.
class Counter {
  static count = 0
  static label = 'c'
  static bump(): number {
    Counter.count++
    Counter.count += 2
    return Counter.count
  }
  hit(): void {
    Counter.count = Counter.count * 10
    Counter.label += '!'
  }
}
export function probe(): string {
  const a = Counter.bump()
  new Counter().hit()
  const b = ++Counter.count
  return JSON.stringify([a, b, Counter.count, Counter.label])
}
