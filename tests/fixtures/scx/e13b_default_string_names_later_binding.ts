export function probe(): string {
  const { a = 'b', b } = {} as any
  return JSON.stringify([a, b])
}
