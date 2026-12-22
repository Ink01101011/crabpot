export function probe(): string {
  const fs: Array<() => number> = []
  let v = -1
  let k = 0
  while (k < 3) {
    const v = k * 2
    fs.push(() => v)
    k++
  }
  return JSON.stringify([fs.map((f) => f()), v])
}
