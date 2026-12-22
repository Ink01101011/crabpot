function parse(s: string): string { return "mod:" + s }
function f(a: string = parse("d")): string {
  const parse = (s: string) => "loc:" + s
  return a + "," + parse("b")
}
export function probe(): string { return f() + "|" + f("given") }
