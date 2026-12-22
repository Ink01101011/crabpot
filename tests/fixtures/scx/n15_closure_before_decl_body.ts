export function probe(): string {
  const v = 'outer'
  const g = (): string => {
    const read = (): string => v
    let m = ''
    try { m = read() } catch (e) { m = String(e) }
    const v = 'inner'
    return m + ',' + read()
  }
  return g() + ',' + v
}
