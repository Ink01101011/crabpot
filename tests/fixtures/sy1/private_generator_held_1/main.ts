class Q {
  *#walk() { yield 1; yield 2; yield 3 }
  run(): number[] {
    const g = this.#walk()
    const r: number[] = []
    for (const x of g) { r.push(x); break }
    for (const x of g) r.push(x)
    return r
  }
}
export function probe(): string {
  return JSON.stringify(new Q().run())
}
