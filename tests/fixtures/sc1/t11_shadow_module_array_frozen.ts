const items = [1, 2, 3]
export function probe(): string {
  let out = 0
  {
    const items = [10]
    items.push(20)
    out += items.length
  }
  return String(out) + JSON.stringify(items)
}
