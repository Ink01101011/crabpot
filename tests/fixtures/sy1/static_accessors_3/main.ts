// A static field on the base and a static accessor of the same name on the subclass (and back).
const log: string[] = []
class B extends Error { static x = 1; static get y(): number { return 2 } }
class S extends B {
  static get x(): number { log.push('S.x'); return 100 }
  static set x(v: number) { log.push('S.x=' + v) }
  static y = 20
}
export function probe(): string {
  S.x = 5
  B.x = 6
  return JSON.stringify([B.x, S.x, B.y, S.y, log])
}
