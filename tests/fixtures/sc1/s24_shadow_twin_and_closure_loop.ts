export function probe(): string {
  const fs: Array<() => string> = []
  const t = "top"
  for (let k = 0; k < 2; k++) {
    if (k === 0) { const t = "a" + k; fs.push(() => t) }
    else { const t = "b" + k; fs.push(() => t) }
  }
  fs.push(() => t)
  return fs.map((f) => f()).join(",")
}
