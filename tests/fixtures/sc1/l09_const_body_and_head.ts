export function probe(): string {
  const fs: Array<() => string> = []
  for (let i = 0; i < 3; i++) { const sq = i * i; fs.push(() => `${i}:${sq}`) }
  for (const x of [7, 8]) { fs.push(() => `x${x}`) }
  return fs.map((f) => f()).join(",")
}
