// A generator method (the p-limit / yaml shape) iterated by for-of and spread; one with no yield.
class Tree {
  kids: Tree[] = []
  name: string
  constructor(name: string) { this.name = name }
  *walk(depth: number): Generator<string> {
    yield '-'.repeat(depth) + this.name
    for (const k of this.kids) for (const s of k.walk(depth + 1)) yield s
  }
  *none(): Generator<string> {}
}
export function probe(): string {
  const t = new Tree('root')
  const a = new Tree('a')
  t.kids.push(a, new Tree('b'))
  a.kids.push(new Tree('c'))
  const out: string[] = []
  for (const s of t.walk(0)) out.push(s)
  return JSON.stringify([out, [...t.walk(1)], [...t.none()]])
}
