class B extends Error { static x = 1 }
class S extends B {
  static w = 0
  static { this.x += 5; this.w = this.x }
}
export function probe(): string {
  return JSON.stringify([S.x, B.x, S.w])
}
