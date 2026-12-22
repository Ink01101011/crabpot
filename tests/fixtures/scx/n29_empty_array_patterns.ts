function fs2([]: any): string { return 'ok' }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  t(() => { const [] = new Set([1]); return 'set' })
  t(() => { const [, ,] = [1]; return 'holes' })
  t(() => { const [, ,] = new Map([[1, 2]]); return 'map' })
  t(() => { const [] = 5 as any; return 'no' })
  t(() => { const [] = null as any; return 'no' })
  t(() => { const [] = 'abc'; return 'str' })
  t(() => fs2([1]))
  t(() => fs2(7))
  t(() => { const [[]] = [[1]]; return 'nested' })
  t(() => { const [[]] = [3] as any; return 'no' })
  return r.join(' / ')
}
