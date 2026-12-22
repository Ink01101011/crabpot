// The yocto-queue shape: `*[Symbol.iterator]()` walking a linked list, iterated by for-of.
class Node2 { value: number; next: Node2 | undefined = undefined; constructor(v: number) { this.value = v } }
class Queue {
  #head: Node2 | undefined
  #tail: Node2 | undefined
  #size = 0
  enqueue(v: number): void {
    const n = new Node2(v)
    if (this.#head) { this.#tail!.next = n; this.#tail = n } else { this.#head = n; this.#tail = n }
    this.#size++
  }
  get size(): number { return this.#size }
  *[Symbol.iterator](): Generator<number> {
    let current = this.#head
    while (current) { yield current.value; current = current.next }
  }
}
export function probe(): string {
  const q = new Queue()
  const out: number[] = []
  for (const v of q) out.push(v)
  q.enqueue(1); q.enqueue(2); q.enqueue(3)
  for (const v of q) out.push(v)
  for (const v of q) out.push(v * 10)
  return JSON.stringify([out, q.size, Object.keys(q)])
}
