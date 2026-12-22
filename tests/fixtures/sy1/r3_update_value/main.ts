// `this.#n++` / `--this.#n` as statements and as values; a string field is converted (ToNumeric).
class C {
  #n = 0
  #s: any = '5'
  run(): number[] {
    this.#n++
    const a = this.#n++
    const b = ++this.#n
    const c = this.#n--
    const d = --this.#n
    const e = this.#s++
    this.#n += 10
    this.#n *= 2
    return [a, b, c, d, e, this.#s, this.#n]
  }
}
export function probe(): string {
  return JSON.stringify(new C().run())
}
