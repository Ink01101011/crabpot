export function probe(): string {
  let e = "o"
  const out: string[] = []
  {
    let e = "b"
    try { throw new Error("t") } catch (e: any) { out.push(e.message); { let e = "z"; out.push(e) } }
    out.push(e)
  }
  out.push(e)
  return out.join(",")
}
