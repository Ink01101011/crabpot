export function probe(): string {
  const { a: [x, ...ys], b: [[z]] } = { a: "q\u{1F600}r", b: [[4]] } as any
  return JSON.stringify([x, ys, z])
}
