export function probe(): string {
  const xs: any[] = new Array(3)
  xs[0] = 1
  const [h, ...r] = xs
  return JSON.stringify([h, r, r.length, 1 in r])
}
