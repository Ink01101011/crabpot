// A generator method left unfinished (a for-of break, a destructuring, an abandoned spread source)
// runs nothing more: Python closing it when it is collected must not run any of its code.
class G {
  log: string[] = [];
  *steps(): Generator<number> {
    this.log.push('start')
    yield 1
    this.log.push('after 1')
    yield 2
    this.log.push('after 2')
  }
  *[Symbol.iterator](): Generator<number> {
    this.log.push('iter')
    yield 10
    this.log.push('iter after 10')
    yield 20
  }
}
export function probe(): string {
  const g = new G()
  for (const v of g.steps()) { if (v === 1) break }
  const [first] = g
  for (const v of g) { if (v === 10) break }
  const after = [...g.log]
  return JSON.stringify([first, after])
}
