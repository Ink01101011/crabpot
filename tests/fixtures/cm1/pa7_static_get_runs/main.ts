// Row A: `static get X()`: each `C.X` read runs the getter; identity holds across reads; an
// instance does not see the static; a static method still calls.
const ANY = { any: true }
const state = { reads: 0 }
class Cmp {
  static get ANY() { state.reads += 1; return ANY }
  static make() { return 1 }
}
export function probe(): string {
  const a = Cmp.ANY, b = Cmp.ANY
  return JSON.stringify([a === b, a === ANY, state.reads, Cmp.make(), (new Cmp() as any).ANY === undefined])
}
