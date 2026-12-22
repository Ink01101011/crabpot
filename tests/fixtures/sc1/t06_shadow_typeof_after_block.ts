function helper(): string { return "h" }
export function probe(): string {
  const t: string[] = []
  if (true) {
    const helper = 5
    t.push(typeof helper)
  }
  t.push(typeof helper)
  return t.join(",") + helper()
}
