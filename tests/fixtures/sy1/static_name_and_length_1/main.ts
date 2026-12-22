class B extends Error { static name = 'custom' }
class S extends B {}
export function probe(): string {
  return JSON.stringify([B.name, S.name])
}
