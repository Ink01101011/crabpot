// Array destructuring of an iterable instance reads its first items.
class Pair {
  *[Symbol.iterator](): Generator<string> { yield 'x'; yield 'y'; yield 'z' }
}
export function probe(): string {
  const [a, b] = new Pair()
  const [c, , d, e] = new Pair()
  return JSON.stringify([a, b, c, d, e === undefined])
}
