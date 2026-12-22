// Private methods called from public ones (the yaml YAMLMap shape); not own keys.
class Map2 {
  items: string[] = []
  flow = false
  toString(): string {
    return this.flow ? this.#flowStr(this.items) : this.#blockStr(this.items, '- ')
  }
  #blockStr(items: string[], dash: string): string {
    return items.map(i => dash + i).join('\n')
  }
  #flowStr(items: string[]): string { return '[' + items.join(', ') + ']' + this.#count() }
  #count(): string { return '#' + this.items.length }
}
export function probe(): string {
  const m = new Map2()
  m.items.push('a', 'b')
  const block = m.toString()
  m.flow = true
  return JSON.stringify([block, m.toString(), Object.keys(m)])
}
