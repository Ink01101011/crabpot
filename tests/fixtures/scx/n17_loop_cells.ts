export function probe(): string {
  const out: string[] = []
  const fs: Array<() => number> = []
  for (let i = 0; i < 6; i++) { fs.push(() => i); if (i % 2) { i++; continue } }
  out.push(JSON.stringify(fs.map((f) => f())))
  const inc: Array<() => number> = []
  const rd: Array<() => number> = []
  for (let i = 0; i < 3; i++) { inc.push(() => ++i); rd.push(() => i) }
  inc.forEach((f, ix) => { if (ix !== 1) f() }); inc.slice(0, 1).forEach((f) => f())
  out.push(JSON.stringify(rd.map((f) => f())))
  const later: Array<() => number> = []
  for (const k of [1, 2]) {
    let c = k
    const add = (n: number): void => { c += n }
    add(2); c *= 3
    out.push(String(c))
    later.push(() => c)
    let x: number | undefined
    const set = (): number => (x ??= k * 7)
    out.push(String(set()) + String(x))
    let y = 10
    const g = (): number => y++
    out.push(String(g()) + ',' + String(y++) + ',' + String(g()))
    let a = 0, b = 0
    const d = (): void => { [a, b] = [b + 1, a + 2] }
    d(); d()
    out.push(String(a) + String(b))
    const h = (): () => number => () => c
    const hh = h()
    out.push(String(hh()))
  }
  out.push(later.map((f) => String(f())).join(''))
  let n = 0
  outer: for (let j = 0; j < 3; j++) {
    const fj = (): number => j
    for (const q of [1, 2]) { if (q === 2) { j += 0; continue outer } n += fj() }
  }
  out.push(String(n))
  return out.join(' / ')
}
