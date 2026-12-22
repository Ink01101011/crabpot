export function probe(): string {
  const r: string[] = []
  try { const { a: { b } = {} } = { a: null } as any; r.push(String(b)) } catch (e) { r.push(String(e)) }
  try { const [{ c } = {}] = [null] as any[]; r.push(String(c)) } catch (e) { r.push(String(e)) }
  try { const src: any = { a: null }; const { a: { d } = { d: 1 } } = src; r.push(String(d)) } catch (e) { r.push(String(e)) }
  return r.join(' / ')
}
