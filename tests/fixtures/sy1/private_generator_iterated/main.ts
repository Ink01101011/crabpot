class Q {
  #xs = [1, 2, 3];
  *#walk() { for (const x of this.#xs) yield x * 2 }
  all(): number[] { return [...this.#walk()] }
  first(): number { for (const x of this.#walk()) return x; return -1 }
}
export function probe(): string {
  const q = new Q()
  return JSON.stringify([q.all(), q.first()])
}
