export function probe(): string {
  const xs: any[] = [undefined, 2, 3]
  const [p = xs.pop(), q, r] = xs
  const ys: any[] = [undefined, 7]
  const [s = ys.splice(0, 2).length, t] = ys
  return JSON.stringify([p, q, r === undefined, s, t === undefined, xs, ys])
}
