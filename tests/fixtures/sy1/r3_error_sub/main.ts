// A base Error class whose constructor calls a method a subclass overrides that reads the
// subclass's #field before its fields exist: V8's TypeError.
class Base extends Error {
  constructor(m: string) {
    super(m)
    this.init()
  }
  init(): void {}
}
class Sub extends Base {
  #ready = true
  init(): void { this.label = String(this.#ready) }
  label = ''
}
export function probe(): string {
  try {
    return new Sub('m').label
  } catch (e) {
    return (e as Error).name + ': ' + (e as Error).message
  }
}
