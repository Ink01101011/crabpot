export function probe(): string {
  let x: string = "abc"
  let out = x.length
  {
    let x: number[] = [1, 2, 3, 4]
    out += x.length
  }
  if (typeof x === "string") {
    {
      const x = 42
      out += x
    }
    out += x.length
  }
  return String(out)
}
