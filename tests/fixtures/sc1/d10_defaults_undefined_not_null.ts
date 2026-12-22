export function probe(): string {
  const { a = 1, b = 2, o: { c = 3 } = {} } = { a: undefined, b: null } as any
  const [x = 5, y = 6] = [undefined, null]
  return JSON.stringify([a, b, c, x, y])
}
