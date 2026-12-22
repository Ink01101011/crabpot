class T {
  *entries() { yield 1 }
}
export function probe(): string {
  const m = new Map([['a', 1]])
  const it = m.entries()
  return JSON.stringify([...new T().entries(), it.next().value])
}
