// A field defines an own property over an accessor of the chain: later writes and reads take the
// own property; an instance without it still runs the accessor; a base constructor's
// `this.x = v` runs the subclass's setter (its field is not defined yet); computed access too.
const log: string[] = []
class A extends Error {
  get v(): number { log.push('A.get'); return -1 }
  set v(x: number) { log.push('A.set ' + x) }
  get r(): number { return 7 }
}
class F extends A { v = 1; r = 2 }
class P extends Error { w: number; constructor() { super('p'); this.w = 3 } }
class Q extends P { get w(): number { log.push('Q.get'); return 30 } set w(x: number) { log.push('Q.set ' + x) } }
class R extends Q { w = 4 }
export function probe(): string {
  const f = new F()
  f.v = 5
  f.r = 6
  const k = 'v'
  const a = new A()
  a.v = 9
  const q = new Q()
  const rr = new R()
  rr.w = 8
  return JSON.stringify([f.v, (f as any)[k], f.r, Object.keys(f), a.v, Object.keys(a), q.w, Object.keys(q), rr.w, Object.keys(rr), log])
}
