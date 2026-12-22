const log: string[] = []
class B extends Error { get k(): any { return 'acc' } set k(v: any) { log.push('set:' + v) } }
class S extends B { get k(): any { return 'acc' } set k(v: any) { log.push('set:' + v) } }

export function probe(): string {
  const r: unknown[] = []
  const t = (f: () => unknown) => { try { const v = f(); r.push(typeof v === 'function' ? 'fn' : v === undefined ? 'undef' : v) } catch (e) { r.push('E:' + (e as Error).constructor.name) } }
  let s: any
  t(() => { s = new S(); return 'made' })
  t(() => s.k)
  t(() => typeof s.k === 'function' ? s.k() : 'nf')
  t(() => (S as any).k)
  t(() => Object.keys(s).join(','))
  t(() => (B as any).k)
  t(() => { s.k = 'iw'; return s.k })
  t(() => typeof s.k === 'function' ? s.k() : s.k)
  r.push(log.join('|'))
  return JSON.stringify(r)
}
