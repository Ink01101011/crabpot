let count = 0
export function probe(): string {
  {
    let count = 5
    const inc = () => { count = count + 1; return count }
    inc(); inc()
    return String(count) + "/" + String(globalCount())
  }
}
function globalCount(): number { return count }
