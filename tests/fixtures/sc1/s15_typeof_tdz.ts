export function probe(): string {
  let y = 1
  {
    try { return typeof y } catch (e: any) { return e.name + ": " + e.message } finally { }
    let y = 2
  }
}
