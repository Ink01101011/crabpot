export function parse(s: string): string { return "mod:" + s }
function f(): string {
  let msg = ""
  try { msg = parse("x") } catch (e: any) { msg = e.name + ": " + e.message }
  const parse = (s: string) => "loc:" + s
  return msg + " / " + parse("y")
}
export function probe(): string { return f() }
