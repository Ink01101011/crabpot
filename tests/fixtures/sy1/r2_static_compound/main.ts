// Static fields written by the class's own methods (plain and compound), read by an initializer
// before their own initializer ran, and written through a subclass (an own field of the subclass).
class Counter extends Error {
  static a = Counter.b + 1
  static b = 2
  static total = 0
  static label = 'n'
  static bump(n: number): number {
    for (let i = 0; i < n; i++) Counter.total += 1
    Counter.label += String(n)
    Counter.b = Counter.b * 10
    return Counter.total
  }
  static reset(): void { Counter.total = 0 }
}
class Sub extends Counter {}
export function probe(): string {
  const first = Counter.bump(3)
  Sub.total = 100
  const sub = Sub.total
  Counter.reset()
  return JSON.stringify([Counter.a, Counter.b, first, Counter.label, sub, Counter.total, Sub.total])
}
