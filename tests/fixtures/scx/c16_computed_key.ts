export function probe(): string {
  const k = 'b'
  let n = 0
  const { [k]: v, [(n++, 'c')]: w = 'dw', ...rest } = { a: 1, b: 2, d: 4 } as any
  return JSON.stringify([v, w, n, rest])
}
