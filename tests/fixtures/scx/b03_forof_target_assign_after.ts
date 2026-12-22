export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 6; i++) { fs.push(() => i); for (i of [i + 1]) {} }
  return JSON.stringify(fs.map((f) => f()))
}
