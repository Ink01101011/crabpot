export function probe(): string {
  const fs: Array<() => number> = []
  for (let i = 0; i < 20; i++) {
    for (let k = 0; k < 2; k++) { fs.push(() => i); i += 1 }
  }
  return JSON.stringify(fs.map((f) => f()))
}
