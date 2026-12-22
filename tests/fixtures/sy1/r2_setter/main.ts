// A setter paired with a getter (the setter first in source), a write through this and through
// the instance; accessors are not own keys but are `in`.
class Temp {
  _c = 0
  set celsius(v: number) { this._c = v; this.log.push('set ' + v) }
  get celsius(): number { return this._c }
  log: string[] = []
  warm(): void { this.celsius = this.celsius + 5 }
}
export function probe(): string {
  const t = new Temp()
  t.celsius = 20
  t.warm()
  const r = t.celsius = 7
  return JSON.stringify([t.celsius, r, t.log, Object.keys(t), 'celsius' in t])
}
