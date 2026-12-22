export function probe(): string {
  const fs: Array<() => string> = []
  for (let i = 0; i < 5; i++) {
    if (i % 2 === 0) continue
    fs.push(() => "v" + i)
  }
  return fs.map((f) => f()).join(",")
}
