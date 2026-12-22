// `#m in o` for a class with private methods only.
class M extends Error {
  #m(): number { return 1 }
  static has(o: object): boolean { return #m in o }
}
class N extends M {}
export function probe(): string {
  return JSON.stringify([M.has(new M('a')), M.has(new N('b')), M.has({}), M.has([])])
}
