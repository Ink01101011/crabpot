export function probe(): string {
  const st = new Set([1, 2, 3])
  const [a, ...r] = st
  const m = new Map([["k", 1], ["j", 2]])
  const [e, ...t] = m
  return JSON.stringify([a, r, e, t])
}
