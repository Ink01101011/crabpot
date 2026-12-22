export function probe(): string {
  const fs: Array<() => number> = []
  let n = 100
  let k = 0
  while (k < 2) { let n = k; fs.push(() => n); n += 10; k++ }
  return JSON.stringify(fs.map((f) => f())) + n
}
