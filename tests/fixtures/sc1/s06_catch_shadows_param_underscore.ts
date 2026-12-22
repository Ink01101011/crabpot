function g(_: number): string {
  let r = ""
  try { JSON.parse("{") } catch (_) { r = "caught" }
  return r + (_ + 1)
}
export function probe(): string { return g(41) }
