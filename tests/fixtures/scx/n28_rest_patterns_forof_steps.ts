export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  t(() => { const [a, ...[b, c]] = [1, 2, 3, 4]; return '' + a + b + c })
  t(() => { const [a, ...{ length }] = 'xyz'; return a + length })
  t(() => { const [, ...[x = 9, ...more]] = [1]; return x + JSON.stringify(more) })
  t(() => { let s = ''; for (const [k, v = 0] of [['a', 1], ['b']] as any[]) s += k + v; return s })
  t(() => { let s = ''; for (const [k, [m, n] = [7, 8]] of [['a', [1, 2]], ['b']] as any[]) s += k + m + n; return s })
  t(() => { let s = ''; for (const [k, ...rest] of ['abc', 'de']) s += k + rest.join(''); return s })
  t(() => { let s = ''; for (const [k = 'd'] of [5] as any[]) s += k; return s })
  t(() => { let s = ''; for (const [k = 'd'] of [null] as any[]) s += k; return s })
  t(() => { let s = ''; for (const [{ a } = { a: 'z' }] of [[], [{ a: 'y' }]] as any[]) s += a; return s })
  return r.join(' / ')
}
