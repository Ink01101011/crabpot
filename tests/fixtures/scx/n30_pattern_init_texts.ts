export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const o: any = {}
  t(() => { const [a] = -5 as any; return 'no' + a })
  t(() => { const [a] = true as any; return 'no' + a })
  t(() => { const [a] = { a: 1 } as any; return 'no' + a })
  t(() => { const [a] = o.x; return 'no' + a })
  t(() => { const [a] = (null as any); return 'no' + a })
  t(() => { const [a = 1] = {} as any; return 'no' + a })
  t(() => { const [a] = 1.5 as any; return 'no' + a })
  t(() => { const [a, b] = 7 as any; return 'no' + a + b })
  t(() => { const [] = 5 as any; return 'no' })
  t(() => { const [] = null as any; return 'no' })
  return r.join(' / ')
}
