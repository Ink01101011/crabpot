function pk({ ['x' + 1]: v, ...rest }: any): string { return v + JSON.stringify(rest) }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e)) } }
  const k = 'b'
  t(() => { const { [k]: q } = null as any; return 'no' + q })
  t(() => { const { [k]: {} } = {} as any; return 'no' })
  t(() => { const { a: { [k]: q } = {} } = { a: null } as any; return 'no' + q })
  t(() => { const o2: any = {}; o2[2] = 'two'; const { [1 + 1]: q } = o2; return q })
  t(() => { const { '1': b } = ['a', 'b'] as any; return b })
  t(() => { const { '0': c, ...rest } = 'xy' as any; return c + JSON.stringify(rest) })
  t(() => { const o: any = { b: 2 }; o['10'] = 1; const { '10': c, ...rest } = o; return c + JSON.stringify(rest) })
  t(() => pk({ x1: 'v', y: 2 }))
  t(() => { let n = 0; const log: string[] = []; const key = (s: string): string => { log.push(s); n++; return s }; const { [key('a')]: a = key('da'), [key('b')]: { [key('c')]: c } } = { b: { c: 3 } } as any; return a + c + log.join('') + n })
  t(() => { const { [true as any]: tv, [null as any]: nv } = { true: 'T', null: 'N' } as any; return tv + nv })
  return r.join(' / ')
}
