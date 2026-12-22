// Row B: symbols as sentinels: identity, typeof, description, Symbol.for, loose equality,
// truthiness, a Map keyed by a symbol, and `in` on objects.
const ANY = Symbol('any')
export function probe(): string {
  const m = new Map()
  m.set(ANY, 1)
  const out = [ANY === ANY, Symbol('any') === ANY, typeof ANY, ANY.description, Symbol().description === undefined,
    Symbol.for('k') === Symbol.for('k'), Symbol.for('k') === Symbol('k'), ANY == ANY, ANY != Symbol('any'),
    !!ANY, m.get(ANY), m.has(Symbol('any')), ANY in {}, ANY in [], [ANY].includes(ANY)]
  return JSON.stringify(out)
}
