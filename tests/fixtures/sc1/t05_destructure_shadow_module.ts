function size(): number { return -1 }
export function probe(): string {
  const obj = { size: 3, other: 4 }
  let r = ""
  {
    const { size, ...rest } = obj
    r += size + JSON.stringify(rest)
  }
  return r + "|" + size()
}
