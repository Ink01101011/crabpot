export function probe(): string {
  const fs: Array<() => string> = []
  const e = 'outer'
  for (const k of ['a', 'b']) {
    try { throw new Error(k) } catch (e) { fs.push(() => (e as Error).message) }
  }
  return fs.map((f) => f()).join('') + e
}
