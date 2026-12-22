// Static fields and static blocks run in source order once the class exists; `this` is the class.
const log: string[] = []
class Conf {
  static a = 1
  static b = Conf.a + 1
  static early = String(Conf.late)
  static {
    log.push('block ' + this.a + ',' + this.b)
    this.c = this.a * 10
  }
  static c: number = 0
  static late = 'L'
  static n = null
  static u
  static {
    log.push('second ' + String(Conf.c) + ',' + Conf.late)
  }
}
export function probe(): string {
  return JSON.stringify([log, Conf.a, Conf.b, Conf.c, Conf.early, Conf.late, Conf.n, String(Conf.u)])
}
