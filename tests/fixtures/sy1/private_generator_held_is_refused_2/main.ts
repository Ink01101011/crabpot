function take(it: Iterable<number>): number[] { const r: number[] = []; for (const x of it) { r.push(x); if (r.length === 2) break } return r }
class Q {
  *#walk() { yield 1; yield 2; yield 3 }
  run(): number[] {
    const g = this.#walk()
    const a = take(g)
    const b = [...g]
    return [...a, ...b]
  }
}
export function probe(): string {
  return JSON.stringify(new Q().run())
}
