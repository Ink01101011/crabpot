export function probe(): string {
  const [a, b = a * 10, { c = b + 1 } = {}] = [2] as any[]
  const { p, q = p + "!" } = { p: "hi" } as any
  return JSON.stringify([a, b, c, p, q])
}
