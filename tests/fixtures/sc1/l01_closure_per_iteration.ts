export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 3; i++) { fs.push(() => i) }
  return JSON.stringify(fs.map((f) => f()))
}
