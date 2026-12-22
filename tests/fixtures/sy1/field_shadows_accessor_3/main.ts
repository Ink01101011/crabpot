const log: string[] = []
class B extends Error { x = 1 }
class S extends B {
  get x(): number { log.push('get'); return 99 }
  set x(v: number) { log.push('set ' + v) }
}
export function probe(): string {
  const s = new S()
  const r = s.x
  return JSON.stringify([r, log, Object.keys(s)])
}
