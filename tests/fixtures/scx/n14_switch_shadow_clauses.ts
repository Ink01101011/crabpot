export function probe(): string {
  const x = 'o'
  const r: string[] = []
  for (const k of [1, 2, 3, 4]) {
    try {
      switch (k) {
        case 1: r.push('1' + x); break
        case 2: const x = 't' + k; r.push('2' + x)
        // falls through
        case 3: r.push('3' + x); break
        default: { const f = (): string => x; r.push('d' + f()) }
      }
    } catch (e) { r.push(String(e)) }
  }
  return r.join(',') + '|' + x
}
