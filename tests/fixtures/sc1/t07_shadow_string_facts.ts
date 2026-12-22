export function probe(): string {
  let s: any = [1, 2, 3]
  let out = ""
  for (const k of ["ab", "cde"]) {
    const s = k
    out += s.length + s.toUpperCase()
  }
  return out + s.length
}
