export function probe(): string {
  const r: number[] = []
  for (let i = 0; i < 3; i++) { const f = () => i; r.push(f()); if (i > 5) i = 100 }
  return JSON.stringify(r)
}
