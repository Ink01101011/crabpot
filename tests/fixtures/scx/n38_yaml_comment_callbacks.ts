interface Item { v: string; comment?: string }
function stringify(item: Item, onComment?: () => void, onChompKeep?: () => void): string {
  if (item.v.startsWith('c') && onComment) onComment()
  if (item.v.endsWith('k') && onChompKeep) onChompKeep()
  return '[' + item.v + ']'
}
export function probe(): string {
  const items: Item[] = [{ v: 'ck', comment: 'x' }, { v: 'b', comment: 'y' }, { v: 'c' }]
  const lines: string[] = []
  let chompKeep = false
  for (const item of items) {
    let comment = item.comment
    let str = stringify(item, () => (comment = null as any), () => (chompKeep = true))
    if (comment) str += ' #' + comment
    lines.push(str)
  }
  let reqNewline = false
  for (const item of items) {
    let comment = item.comment
    if (comment) reqNewline = true
    let str = stringify(item, () => (comment = null as any)) || '?'
    if (comment) str += '!' + comment
    lines.push(str)
  }
  return lines.join(',') + ':' + chompKeep + ':' + reqNewline
}
