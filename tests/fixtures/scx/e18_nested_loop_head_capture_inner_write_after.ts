export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 2; i++) {
    for (let k = 0; k < 2; k++) { fs.push(() => i * 10 + k) }
    i += 0
  }
  return JSON.stringify(fs.map((f) => f()))
}
