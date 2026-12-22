// A `declare` field emits nothing: no own property until written; reads are undefined before.
class Node2 {
  declare range?: number[]
  declare anchor?: string
  value: number = 1
  setRange(r: number[]): void { this.range = r }
  hasRange(): string { return String(this.range) }
}
export function probe(): string {
  const n = new Node2()
  const out: unknown[] = ['range' in n, n.hasRange(), Object.keys(n).join(','), String(n.anchor)]
  n.setRange([1, 2])
  out.push('range' in n, n.hasRange(), Object.keys(n).join(','), 'anchor' in n)
  return JSON.stringify(out)
}
