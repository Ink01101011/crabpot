export function probe(): string {
  let v = "outer"
  {
    const read = () => v
    let msg = ""
    try { msg = read() } catch (e: any) { msg = e.name }
    let v = "inner"
    return msg + "," + read()
  }
}
