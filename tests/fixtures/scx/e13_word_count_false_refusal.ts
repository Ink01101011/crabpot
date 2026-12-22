export function probe(): string {
  const { a = 'b', b } = {} as any
  const { opts: { indent } = { indent: 2 } } = {} as any
  return JSON.stringify([a, b, indent])
}
