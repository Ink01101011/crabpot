function indented(f: (d: string[]) => void, d: string[]): void { f(d) }
export function probe(): string {
  const out: string[] = []
  const items = [10, 20, 30]
  for (let i = 0; i < items.length; i++) {
    const item = items[i]!
    if (i >= 1) {
      indented((d) => {
        d.push(`if ${i} < ${item}`)
        indented((d2) => { d2.push(`x[${i}]`) }, d)
      }, out)
    }
  }
  return out.join(";")
}
