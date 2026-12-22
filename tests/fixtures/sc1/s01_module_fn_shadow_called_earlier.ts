export function parse(s: string): string { return "mod:" + s }
function f(): string {
  const before = parse("a")
  const g = () => {
    const parse = (s: string) => "loc:" + s
    return parse("b")
  }
  return before + "," + g() + "," + parse("c")
}
export function probe(): string { return f() }
