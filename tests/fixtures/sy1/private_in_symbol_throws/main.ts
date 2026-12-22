class A { #x = 1; static has(o: unknown): boolean { return #x in (o as object) } }
class B { #x = 1; static has(o: unknown): boolean { return #x in (o as object) } }
export function probe(): string {
  const r: unknown[] = [A.has(new A()), A.has(new B()), B.has(new A()), A.has({}), A.has([]), A.has(A), A.has(() => 1)]
  for (const v of [null, undefined, 1, 'x', true, Symbol('s'), 10n]) {
    try { r.push(A.has(v)) } catch (e) { r.push((e as Error).constructor.name + ': ' + (e as Error).message) }
  }
  return JSON.stringify(r)
}
