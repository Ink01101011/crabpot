// A private method called on another instance, a subclass instance and a foreign object.
class Doc extends Error {
  #aliasCount(n: number): number { return n * 2 }
  static count(o: any, n: number): string {
    try { return String(o.#aliasCount(n)) } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
class SubDoc extends Doc {}
export function probe(): string {
  return JSON.stringify([Doc.count(new Doc('a'), 2), Doc.count(new SubDoc('b'), 3), Doc.count({}, 1), Doc.count(null, 1)])
}
