const n = 100
export function probe(): string {
  const out: any[] = []
  {
    let n = 1
    n++
    n += 2
    out.push({ n })
  }
  out.push({ n })
  return JSON.stringify(out)
}
