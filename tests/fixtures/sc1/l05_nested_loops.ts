export function probe(): string {
  const fs: Array<() => string> = []
  for (let i = 0; i < 2; i++) {
    for (let j = 0; j < 2; j++) { fs.push(() => `${i}${j}`) }
    fs.push(() => `${i}-`)
  }
  return fs.map((f) => f()).join(",")
}
