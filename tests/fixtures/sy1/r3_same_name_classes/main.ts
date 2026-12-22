// Two classes (base and subclass) each declare #x: two distinct slots.
class Base extends Error {
  #x = 'base'
  baseX(): string { return this.#x }
  setBase(v: string): void { this.#x = v }
}
class Sub extends Base {
  #x = 'sub'
  subX(): string { return this.#x }
}
export function probe(): string {
  const s = new Sub('m')
  s.setBase('B2')
  return JSON.stringify([s.baseX(), s.subX(), Object.keys(s)])
}
