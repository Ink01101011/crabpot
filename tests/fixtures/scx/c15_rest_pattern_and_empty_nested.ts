export function probe(): string {
  const r: string[] = []
  const [a, ...[b, c]] = [1, 2, 3, 4]
  r.push('' + a + b + c)
  try { const { a: {} } = {} as any; r.push('no') } catch (e) { r.push(String(e)) }
  try { const { a: [] } = {} as any; r.push('no') } catch (e) { r.push(String(e)) }
  try { const { a: [z] } = { a: 5 } as any; r.push('no' + z) } catch (e) { r.push(String(e)) }
  return r.join(' / ')
}
