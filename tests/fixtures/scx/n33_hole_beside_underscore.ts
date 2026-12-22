export function probe(): string {
  const _: any = 'keep'
  const out: string[] = []
  const [p, , q] = [1, 2, 3]
  out.push(String(_) + p + q)
  for (const [m, , n] of [[4, 5, 6]]) out.push(String(m) + n + _)
  out.push([[7, 8, 9]].map(([a, , c]) => String(a) + c + _).join(''))
  out.push([[1, 2, 3, 4]].map(([, , c]) => String(c) + _).join(''))
  const [x = 1, , y] = [undefined, 2, 3]
  out.push(String(x) + y + _)
  out.push(JSON.stringify([3, 1, 2].sort((u, v) => u - v).map((u) => String(u) + _)))
  return out.join(',')
}
