export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const nn: any = null
  t(() => { const { b } = nn; return 'no' + b })
  t(() => { const { b } = null as any; return 'no' + b })
  t(() => { const { b = 1 } = nn; return 'no' + b })
  t(() => { const { b: { c } } = nn; return 'no' + c })
  return r.join(' / ')
}
