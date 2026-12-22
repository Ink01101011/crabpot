function f(p: number): string {
  const g = (): number[] => { const h = (): number => p; const p = 5; return [h(), p] }
  return JSON.stringify(g()) + p
}
export function probe(): string { return f(1) }
