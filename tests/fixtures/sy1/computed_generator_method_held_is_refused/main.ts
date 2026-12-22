class T {
  *['walk']() { yield 1; yield 2; yield 3 }
}
export function probe(): string {
  const g = new T().walk()
  const r: number[] = []
  for (const x of g) { r.push(x); break }
  for (const x of g) r.push(x)
  return JSON.stringify(r)
}
