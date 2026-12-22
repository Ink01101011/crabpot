export function probe(): string {
  let e = "outer"
  const fs: Array<() => string> = []
  try { throw new Error("in") } catch (e: any) { fs.push(() => e.message) }
  fs.push(() => e)
  return fs.map((f) => f()).join(",")
}
