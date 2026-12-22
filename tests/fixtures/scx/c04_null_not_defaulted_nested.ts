export function probe(): string {
  const r: string[] = []
  try { const { a: { b } = { b: 'd' } } = { a: null } as any; r.push(String(b)) } catch (e) { r.push(String(e)) }
  const { a: { b } = { b: 'd' } } = {} as any
  r.push(String(b))
  try { const [[a] = [1]] = [null] as any[]; r.push(String(a)) } catch (e) { r.push(String(e)) }
  const [[c] = [1]] = [] as any[]
  r.push(String(c))
  return r.join(' / ')
}
