export function probe(): string {
  const out: string[] = []
  try { throw new Error("t") } catch (e: any) {
    const f = () => { const e = "inner"; return e }
    out.push(f())
    out.push(e.message)
  }
  return out.join(",")
}
