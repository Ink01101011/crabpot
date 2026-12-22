class Box {
  store: any = undefined
  d: any = null
  pooled(): any { return null }
  a(): string { const { now } = this.store; return 'no' + now }
  b(): string { const { picked } = this.pooled(); return 'no' + picked }
  c(): string { const { x: { y } = this.d } = {} as any; return 'no' + y }
  e(): string { const { q } = this.store as any; return 'no' + q }
}
export function probe(): string {
  const r: string[] = []
  const b = new Box()
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  t(() => b.a())
  t(() => b.b())
  t(() => b.c())
  t(() => b.e())
  return r.join(' / ')
}
