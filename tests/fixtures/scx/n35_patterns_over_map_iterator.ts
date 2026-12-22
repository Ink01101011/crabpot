export function probe(): string {
  const r: string[] = []
  const m = new Map<number, number>([[1, 2], [3, 4]])
  { const [a, ...rest] = m.entries() as any; r.push(JSON.stringify([a, rest])) }
  { const [[a, b]] = m.entries() as any; r.push(JSON.stringify([a, b])) }
  { const [a = 1] = m.keys() as any; r.push(JSON.stringify(a)) }
  { const [, b = 9, c = 7] = m.values() as any; r.push(JSON.stringify([b, c])) }
  return r.join(' / ')
}
