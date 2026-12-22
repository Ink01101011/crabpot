export function probe(): string {
  const r: string[] = []
  for (const [k, v = 0] of [['a', 1], ['b']] as any[]) r.push(k + v)
  for (const { a: { b } } of [{ a: { b: 'x' } }] as any[]) r.push(b)
  return r.join(',')
}
