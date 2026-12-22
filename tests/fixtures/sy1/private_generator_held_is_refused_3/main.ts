class Q {
  *#walk() { yield 1; yield 2 }
  run(): string {
    const g = this.#walk()
    const a = g.next()
    return JSON.stringify(a)
  }
}
export function probe(): string {
  return new Q().run()
}
