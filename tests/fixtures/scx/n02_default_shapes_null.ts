const K: any = { b: 3 }
function mk(): any { return { b: 4 } }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const n: any = { a: null }
  const u: any = {}
  t(() => { const { a: { b } = {} } = n; return String(b) })
  t(() => { const { a: { b } = { e: 1 } } = n; return String(b) })
  t(() => { const { a: { b } = [] } = n; return String(b) })
  t(() => { const { a: { b } = [1] } = n; return String(b) })
  t(() => { const { a: { b } = K } = n; return String(b) })
  t(() => { const { a: { b } = K.x } = n; return String(b) })
  t(() => { const { a: { b } = mk() } = n; return String(b) })
  t(() => { const { a: { b } = 'str' } = n; return String(b) })
  t(() => { const { a: { b } = 5 } = n; return String(b) })
  t(() => { const { a: { b, c } = {} } = n; return String(b) + c })
  t(() => { const { a: { b: { c } } = {} } = n; return String(c) })
  t(() => { const { a: { b } = null } = u; return String(b) })
  t(() => { const { a: { b } = undefined } = u; return String(b) })
  t(() => { const { a: { b } = (null as any) } = u; return String(b) })
  t(() => { const { a: {} = {} } = n; return 'ok' })
  t(() => { const { a: [z] = [] } = n; return String(z) })
  t(() => { const { a: [z] = [] } = { a: 5 } as any; return String(z) })
  t(() => { const [{ b } = K] = [null]; return String(b) })
  t(() => { const [{ b } = {}] = [undefined, 1]; return String(b) })
  t(() => { const { a: { b } } = n; return String(b) })
  t(() => { const { a: { b } = {} } = { a: undefined } as any; return String(b) })
  t(() => { const { a: { ['b']: q } = {} } = n; return String(q) })
  t(() => { const { a: { 'q-r': q } = {} } = n; return String(q) })
  t(() => { const { a: { ...rest } = {} } = n; return JSON.stringify(rest) })
  return r.join(' / ')
}
