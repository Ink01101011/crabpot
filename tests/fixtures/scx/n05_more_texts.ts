function fr({ a: {} }: any): string { return 'ok' }
function fs({ a: [] }: any): string { return 'ok' }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const n: any = { a: null }
  t(() => { const { a: { b = 1 } = {} } = n; return String(b) })
  t(() => { const { a: { b = 1, c } = {} } = n; return String(b) })
  t(() => fr(n))
  t(() => fr({}))
  t(() => fs(n))
  t(() => fs({}))
  t(() => { const { a: [] } = n; return 'ok' })
  t(() => { const [{ a: {} }] = [n]; return 'ok' })
  t(() => { const { a: [] = [] } = n; return 'ok' })
  t(() => { const [[] = []] = [null]; return 'ok' })
  t(() => { const { a: { b } = {} } = { a: 0 } as any; return String(b) })
  return r.join(' / ')
}
