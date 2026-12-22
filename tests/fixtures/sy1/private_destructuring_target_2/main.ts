// Private fields as array-destructuring targets: with holes, from a spread generator and a short
// array, mixed with a local; one whose field initializer has not run yet (V8's TypeError, the
// local after it left unwritten).
class C {
  #a = 0; #b = 0; #c: unknown = 'c'
  set(xs: unknown[]): unknown[] { let l: unknown; [this.#a, , l, this.#c] = xs; return [this.#a, l, this.#c] }
  pair(xs: number[]): number[] { [this.#b, this.#a] = xs; return [this.#a, this.#b] }
}
function* gen() { yield 1; yield 2; yield 3 }
const seen: unknown[] = []
class D {
  #x = this.init([1, 2]); #y = 0
  init(xs: number[]): number {
    let l: unknown = 'old'
    try { [this.#y, l] = xs } finally { seen.push(l) }
    return 1
  }
}
export function probe(): string {
  const c = new C()
  const r: unknown[] = [c.set([1, 2, 3, 4]), c.set([...gen()]), c.set([9]), c.pair([7, 8])]
  try { new D(); r.push('made') } catch (e) { r.push((e as Error).constructor.name, (e as Error).message, seen) }
  return JSON.stringify(r)
}
