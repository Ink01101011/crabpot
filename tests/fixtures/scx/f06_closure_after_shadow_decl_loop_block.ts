export function probe(): string {
  const fs: Array<() => number> = []
  let n = 100
  for (const k of [1, 2]) { let n = k; n += 10; fs.push(() => n) }
  return JSON.stringify(fs.map((f) => f())) + n
}
