export function probe(): string {
  const src: any = { b: 1, "~standard": 2, a: 3 }
  src["10"] = "x"
  src["2"] = "y"
  const { "~standard": _, ...plain } = src
  const { a, ...others } = src
  return JSON.stringify([_, plain, Object.keys(plain), a, Object.keys(others)])
}
