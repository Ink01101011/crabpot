function fp({ a: [z] }: any): string { return String(z) }
function fq({ x: { a: [z] } }: any): string { return String(z) }
function fr({ a: {} }: any): string { return 'ok' }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const src: any = { a: 5, x: { a: 5 }, n: null }
  const und: any = {}
  t(() => { const { a: [z] } = src; return String(z) })
  t(() => { const { a: [z] } = und; return String(z) })
  t(() => { const { x: { a: [z] } } = src; return String(z) })
  t(() => { const { n: [z] } = src; return String(z) })
  t(() => { const { a: {} } = und; return 'ok' })
  t(() => { const { x: { q: {} } } = src; return 'ok' })
  t(() => { const { a: [z] } = { a: 5 } as any; return String(z) })
  t(() => { const { a: [z] } = src.x; return String(z) })
  t(() => { const [{ a: [z] }] = [src]; return String(z) })
  t(() => { return fp(src) })
  t(() => { return fq(src) })
  t(() => { return fr(und) })
  t(() => { const { a: [z] = [] } = src; return String(z) })
  return r.join(' / ')
}
