export function probe(): string {
  const x = 'o'
  const g = (): string => {
    const h = (): string => { let r = ''; { const x = 'h'; r += x } return r + x }
    let r = h(); { const x = 'g'; r += x } return r + x
  }
  return g() + x
}
