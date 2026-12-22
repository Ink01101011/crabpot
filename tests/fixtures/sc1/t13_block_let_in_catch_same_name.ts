export function probe(): string {
  const out: string[] = []
  try { throw new Error("t") } catch (e: any) { out.push(e.message); { let e = "z"; out.push(e) } out.push(e.message) }
  return out.join(",")
}
