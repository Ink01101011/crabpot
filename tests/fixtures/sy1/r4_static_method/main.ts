// Static private methods: called on the class; another receiver is V8's TypeError.
class S extends Error {
  static #make(n: number): string { return 's' + n }
  static make(n: number): string { return S.#make(n) }
  static via(o: any): string {
    try { return o.#make(1) } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
class T extends S {}
export function probe(): string {
  return JSON.stringify([S.make(2), S.via(S), S.via(T), S.via({})])
}
