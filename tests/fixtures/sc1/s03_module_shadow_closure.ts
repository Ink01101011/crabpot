function parse(s: string): string { return "mod:" + s }
function make(tag: string): (v: string) => string {
  const parse = (s: string) => tag + s
  const fn = (v: string) => parse(v)
  return fn
}
export function probe(): string { const g = make("T:"); return g("1") + "," + parse("2") }
