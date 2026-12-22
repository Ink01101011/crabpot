// An early break from for-of over an instance, then a fresh walk; mutation between walks.
class Bag {
  items: string[] = [];
  *[Symbol.iterator](): Generator<string> { for (const i of this.items) yield i.toUpperCase() }
}
export function probe(): string {
  const b = new Bag()
  b.items.push('a', 'b', 'c')
  const out: string[] = []
  for (const x of b) { if (x === 'B') break; out.push(x) }
  b.items.push('d')
  for (const x of b) out.push(x)
  return JSON.stringify(out)
}
