// Row A: assigning a static getter-only accessor throws in a class (strict); refused at run time.
class Cmp {
  static get ANY() { return 1 }
}
export function probe(): string {
  const out: unknown[] = []
  try { (Cmp as any).ANY = 2; out.push('assigned') } catch (e) { out.push(e instanceof TypeError) }
  out.push(Cmp.ANY)
  return JSON.stringify(out)
}
