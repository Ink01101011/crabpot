// Static accessors: a get/set pair over a module variable, a setter alone (reads undefined), a
// getter alone (V8's TypeError on write), compound writes, through a subclass, beside an instance
// member of the same name.
const log: string[] = []
class C extends Error {
  static #store = 1
  static get v(): number { log.push('get'); return C.#store }
  static set v(x: number) { log.push('set ' + x); C.#store = x }
  static set w(x: number) { log.push('w ' + x) }
  static get r(): number { return 5 }
  v(): string { return 'instance v' }
}
class S extends C {}
export function probe(): string {
  const out: unknown[] = []
  out.push(C.v)
  C.v = 3
  C.v += 2
  S.v = 10
  out.push(S.v, C.v)
  C.w = 4
  out.push(C.w === undefined)
  try { (C as any).r = 1; out.push('no throw') } catch (e) { out.push((e as Error).constructor.name) }
  out.push(new C('m').v(), Object.keys(C))
  return JSON.stringify([out, log])
}
