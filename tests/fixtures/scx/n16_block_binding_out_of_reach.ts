const zork = 'module'
export function probe(): string {
  const r: string[] = []
  const outer = (): string => {
    const q = 'enclosing'
    const inner = (): string => { { const q = 'block'; r.push(q) } return q }
    return inner()
  }
  r.push(outer())
  { const zork = 1; r.push(String(zork)) }
  r.push(zork)
  const f = (): string => { { let w = 'in'; r.push(w) } { let w = 'again'; r.push(w) } return zork }
  r.push(f())
  return r.join(',')
}
