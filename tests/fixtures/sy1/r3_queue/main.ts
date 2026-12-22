// The yocto-queue shape: private head, tail and size; a getter reading #size.
class Node2 {
  value: number
  next: Node2 | undefined
  constructor(value: number) { this.value = value; this.next = undefined }
}
class Queue {
  #head: Node2 | undefined
  #tail: Node2 | undefined
  #size = 0
  constructor() { this.clear() }
  enqueue(value: number): void {
    const node = new Node2(value)
    if (this.#head) {
      this.#tail!.next = node
      this.#tail = node
    } else {
      this.#head = node
      this.#tail = node
    }
    this.#size++
  }
  dequeue(): number | undefined {
    const current = this.#head
    if (!current) { return }
    this.#head = this.#head!.next
    this.#size--
    if (!this.#head) { this.#tail = undefined }
    return current.value
  }
  clear(): void { this.#head = undefined; this.#tail = undefined; this.#size = 0 }
  get size(): number { return this.#size }
}
export function probe(): string {
  const q = new Queue()
  q.enqueue(1); q.enqueue(2); q.enqueue(3)
  const a = [q.size, q.dequeue(), q.size, q.dequeue(), q.dequeue(), String(q.dequeue()), q.size]
  return JSON.stringify([a, Object.keys(q)])
}
