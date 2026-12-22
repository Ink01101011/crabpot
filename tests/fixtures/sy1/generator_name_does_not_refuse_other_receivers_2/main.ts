class T {
  *walk() { yield 1; yield 2 }
}
export function probe(): string {
  const t = new T()
  const r: number[] = []
  for (const x of t.walk()) { r.push(x); break }
  for (const x of t.walk()) r.push(x)
  return JSON.stringify(r)
}
