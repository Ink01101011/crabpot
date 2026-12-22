export function probe(): string {
  const s = "a\u{1F600}b\u00e9"
  const [h, ...r] = s
  return JSON.stringify([h, r, r.length])
}
