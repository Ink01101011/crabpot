// A base Error class whose constructor runs a subclass method calling the subclass's private
// method before the subclass's brand exists: V8's TypeError; after construction it works.
class Base extends Error {
  early: boolean
  constructor(m: string, early: boolean) {
    super(m)
    this.early = early
    if (early) this.init()
  }
  init(): void {}
}
class Sub extends Base {
  out = ''
  #tag(): string { return 'tag' }
  get #g(): string { return 'g' }
  init(): void { this.out = this.#tag() + this.#g }
  static has(o: object): boolean { return #tag in o }
}
export function probe(): string {
  let first: string
  try { first = new Sub('m', true).out } catch (e) { first = (e as Error).name + ': ' + (e as Error).message }
  const s = new Sub('m', false)
  s.init()
  return JSON.stringify([first, s.out, Sub.has(s), Sub.has(new Base('b', false))])
}
