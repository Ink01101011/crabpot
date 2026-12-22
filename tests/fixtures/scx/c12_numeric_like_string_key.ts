export function probe(): string {
  const o: any = {}
  o['10'] = 't'
  o['b'] = 2
  const { '10': ten, ...rest } = o
  return JSON.stringify([ten, rest])
}
