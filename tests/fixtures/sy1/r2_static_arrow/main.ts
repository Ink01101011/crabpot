// A static field holding an arrow that reads `this` (the class) when called later.
class Fmt {
  static prefix = '>'
  static fmt = (s: string): string => this.prefix + s
}
export function probe(): string {
  const a = Fmt.fmt('a')
  Fmt.prefix = '#'
  return JSON.stringify([a, Fmt.fmt('b'), typeof Fmt.fmt, typeof Fmt.prefix])
}
