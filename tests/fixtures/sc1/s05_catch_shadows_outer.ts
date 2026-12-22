function f(e: string): string {
  let out = ""
  try { throw new Error("boom") } catch (e: any) { out = e.message }
  return out + "|" + e
}
export function probe(): string { return f("outer") }
