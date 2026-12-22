// `super.x` and `this.x op= v` in static initializers and blocks: a base's static field, static
// getter and an absent name; compound updates of the class's own static through `this`.
class B extends Error { static x = 1; static get g(): number { return 5 } }
class S extends B {
  static y = super.x + super.g
  static z: unknown = super.nope
  static n = 0
  static {
    this.n += super.x
    this.n *= 10
    this.y++
  }
}
export function probe(): string {
  return JSON.stringify([S.y, S.z === undefined, S.n, S.x, B.x])
}
