// yocto-queue's `*drain()`: a generator method calling a public method of `this` per step,
// consumed by for-of with an early break, then by spread.
class Item { value: number; next: Item | undefined = undefined; constructor(v: number) { this.value = v } }
class Q {
  #head: Item | undefined
  #tail: Item | undefined
  enqueue(v: number): void {
    const n = new Item(v)
    if (this.#head) { this.#tail!.next = n; this.#tail = n } else { this.#head = n; this.#tail = n }
  }
  dequeue(): number | undefined {
    const current = this.#head
    if (!current) return undefined
    this.#head = current.next
    return current.value
  }
  *drain(): Generator<number | undefined> {
    while (this.#head) yield this.dequeue()
  }
}
export function probe(): string {
  const q = new Q()
  for (const v of [1, 2, 3, 4]) q.enqueue(v)
  const out: unknown[] = []
  for (const v of q.drain()) { out.push(v); if (v === 2) break }
  out.push([...q.drain()], [...q.drain()])
  return JSON.stringify(out)
}
