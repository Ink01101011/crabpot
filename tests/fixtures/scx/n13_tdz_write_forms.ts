let log = ''
function side(v: number): number { log += 's' + v; return v }
export function probe(): string {
  const r: string[] = []
  const t = (f: () => string): void => { try { r.push(f()) } catch (e) { r.push(String(e) + '|' + log) } log = '' }
  let x = 1
  t(() => { { x = side(2); let x = 3; return 'no' + x } })
  t(() => { { x += side(2); let x = 3; return 'no' + x } })
  t(() => { { x++; let x = 3; return 'no' + x } })
  t(() => { { const y = (x = side(4)); let x = 3; return 'no' + y + x } })
  t(() => { { const y = x++; let x = 3; return 'no' + y + x } })
  t(() => { { let a = 0; a = x = side(5); let x = 3; return 'no' + a + x } })
  t(() => { { for (x of [side(6)]) {} let x = 3; return 'no' + x } })
  t(() => { { for (x of []) {} let x = 3; return 'ok' + x } })
  t(() => { { [x] = [side(7)]; let x = 3; return 'no' + x } })
  t(() => { { x ??= side(8); let x = 3; return 'no' + x } })
  return r.join(' / ') + ' / ' + x
}
