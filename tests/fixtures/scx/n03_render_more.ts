const K: any = { b: 3 }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const n: any = { a: null }
  t(() => { const { a: { b } = [1, 'x'] } = n; return String(b) })
  t(() => { const { a: { b } = [{}] } = n; return String(b) })
  t(() => { const { a: { b } = 1.50 } = n; return String(b) })
  t(() => { const { a: { b } = true } = n; return String(b) })
  t(() => { const { a: { b } = K.x.y } = n; return String(b) })
  t(() => { const { a: { b } = K['x'] } = n; return String(b) })
  t(() => { const { a: { b } = K?.x } = n; return String(b) })
  t(() => { const { a: { b } = `t` } = n; return String(b) })
  t(() => { const { a: { b } = 'it\'s' } = n; return String(b) })
  t(() => { const { a: { b } = -1 } = n; return String(b) })
  t(() => { const { a: { b } = K.f() } = n; return String(b) })
  t(() => { const { a: { b } = new Map() } = n; return String(b) })
  t(() => { const { a: { b } = (K as any) } = n; return String(b) })
  t(() => { const { a: { b } = K! } = n; return String(b) })
  t(() => { const { a: { b } = [] as any } = n; return String(b) })
  return r.join(' / ')
}
