// Logical assignment to private fields, as statements and as values.
class L {
  #a: string | null = null
  #b = ''
  #c = 'c'
  run(): unknown[] {
    this.#a ??= 'A'
    this.#a ??= 'never'
    this.#b ||= 'B'
    this.#c &&= 'C'
    const v = (this.#b ||= 'x')
    const w = (this.#a ??= 'y')
    return [this.#a, this.#b, this.#c, v, w]
  }
}
export function probe(): string {
  return JSON.stringify(new L().run())
}
