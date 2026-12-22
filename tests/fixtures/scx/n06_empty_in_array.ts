export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  t(() => { const [{}] = [null] as any[]; return 'ok' })
  t(() => { const [{}] = [5] as any[]; return 'ok' })
  t(() => { const [{} = {}] = [null] as any[]; return 'ok' })
  t(() => { const [{} = {}] = [] as any[]; return 'ok' })
  return r.join(' / ')
}
