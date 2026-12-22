export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 9; i++) { const f = () => i; fs.push(f); i *= 2 }
  return JSON.stringify(fs.map((f) => f()))
}
