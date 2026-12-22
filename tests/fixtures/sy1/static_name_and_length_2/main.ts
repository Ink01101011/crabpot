class B extends Error { static length = 9 }
class S extends B {}
export function probe(): string {
  return JSON.stringify([B.length, S.length])
}
