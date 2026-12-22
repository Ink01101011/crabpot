export function probe(): string {
  const r: string[] = []
  const a = function f(n: number): string {
    if (n > 0) { const f = 'blk'; r.push(f) }
    try { throw new Error('e') } catch (f) { r.push(typeof f) }
    return typeof f
  }
  r.push(a(1))
  const b = function g(): string {
    { let g = 3; r.push(String(g)) }
    return typeof g
  }
  r.push(b())
  return r.join(',')
}
