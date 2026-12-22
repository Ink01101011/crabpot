export function probe(): string {
  const fs: Array<() => string> = []
  let s = "o"
  for (const k of [1, 2]) {
    let s = "i" + k
    fs.push(() => s)
  }
  fs.push(() => s)
  s = "o2"
  return fs.map((f) => f()).join(",")
}
