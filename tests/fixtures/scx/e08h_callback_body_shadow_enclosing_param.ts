function f(n: number): string {
  const ys = [1, 2].map((s) => { if (s > 5) { const n = 0; return n } return s + n })
  return ys.join(',')
}
export function probe(): string { return f(10) }
