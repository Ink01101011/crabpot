function f(p: number): string {
  const g = (): number => { { const p = 100; if (p < 0) return 0 } return p }
  return String(g())
}
export function probe(): string { return f(7) }
