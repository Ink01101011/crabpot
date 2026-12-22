function fmt(n: number): string { return '<' + n + '>' }
export function probe(): string {
  const inner = (): string => {
    const before = typeof fmt
    var fmt = 'local'
    return before + fmt
  }
  const r = [inner(), fmt(1)]
  for (let i = 0; i < 2; i++) { var fmt2 = i }
  return r.join(',') + fmt2
}
