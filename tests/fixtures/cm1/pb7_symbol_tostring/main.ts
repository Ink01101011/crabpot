// Row B: sym.toString() is 'Symbol(a)' in JS.
export function probe(): string {
  return Symbol('a').toString()
}
