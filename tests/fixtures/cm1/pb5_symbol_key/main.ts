// Row B: a symbol as a property key stays refused.
export function probe(): string {
  const s = Symbol('a')
  const o: Record<symbol, number> = {}
  o[s] = 1
  return String(o[s])
}
