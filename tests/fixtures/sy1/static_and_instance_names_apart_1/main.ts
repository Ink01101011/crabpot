class B extends Error { get size(): number { return 1 } }
class S extends B { static size = 5 }
export function probe(): string {
  const s = new S()
  return JSON.stringify([s.size, S.size])
}
