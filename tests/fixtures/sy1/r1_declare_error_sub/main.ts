// A subclass of an Error class declares a member its base assigns; `in` and keys follow writes.
class Base extends Error {
  code: string = 'E1'
}
class Sub extends Base {
  declare detail?: string
  describe(): string { return this.code + ':' + String(this.detail) }
  set1(): void { this.detail = 'd' }
}
export function probe(): string {
  const s = new Sub('m')
  const a = [s.describe(), 'detail' in s, Object.keys(s).join(',')]
  s.set1()
  a.push(s.describe(), 'detail' in s, Object.keys(s).join(','))
  return JSON.stringify(a)
}
