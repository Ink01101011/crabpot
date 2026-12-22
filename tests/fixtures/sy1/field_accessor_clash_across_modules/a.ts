export class Base extends Error {
  get v(): number { return -1 }
  set v(x: number) { log.push('set ' + x) }
  n = 1
}
export const log: string[] = []
