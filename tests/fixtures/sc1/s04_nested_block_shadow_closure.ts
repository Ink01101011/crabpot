export function probe(): string {
  const fs: Array<() => number> = []
  let i = 1
  {
    let i = 10
    fs.push(() => i)
    i = 11
  }
  fs.push(() => i)
  i = 2
  return JSON.stringify(fs.map((f) => f()))
}
