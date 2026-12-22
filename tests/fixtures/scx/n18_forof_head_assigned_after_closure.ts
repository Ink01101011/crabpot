export function probe(): string {
  const fs: Array<() => number> = []
  for (let x of [1, 2]) { fs.push(() => x); x = x * 10 }
  return JSON.stringify(fs.map((f) => f()))
}
