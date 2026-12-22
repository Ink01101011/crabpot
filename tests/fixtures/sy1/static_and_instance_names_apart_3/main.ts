class B extends Error { static v = 1 }
class S extends B { get v(): number { return 2 } }
export function probe(): string {
  return JSON.stringify([S.v === 1, typeof S.v, new S().v])
}
