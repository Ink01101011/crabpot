export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 6; i++) { i += 1; fs.push(() => i * 10) }
  return JSON.stringify(fs.map((f) => f()))
}
