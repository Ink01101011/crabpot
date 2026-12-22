// Row B: String(sym) is 'Symbol(a)' in JS; refused at run time (one helper serves it and the
// implicit conversions).
export function probe(): string {
  return String(Symbol('a'))
}
