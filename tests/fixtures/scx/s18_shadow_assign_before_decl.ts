export function probe(): string {
  let v = 1
  {
    try { v = 5 } catch (e: any) { return e.name + ": " + e.message }
    let v = 2
    return String(v)
  }
}
