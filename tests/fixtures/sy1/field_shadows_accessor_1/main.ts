const log: string[] = []
class B extends Error { set x(v: number) { log.push('set ' + v) } get x(): number { return -1 } }
class S extends B { x = 1 }
export function probe(): string {
  const s = new S()
  return JSON.stringify([s.x, log, Object.keys(s)])
}
