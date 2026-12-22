export const set = { tag: "set", make(items: number[]): string {
  const set = new Set<number>(items)
  return String(set.size)
} }
export function probe(): string { return set.make([1, 1, 2]) + set.tag }
