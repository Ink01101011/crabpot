export function probe(): string {
  const a = 1
  {
    try { const a = a + 1; return String(a) } catch (e: any) { return e.name + ": " + e.message }
  }
}
