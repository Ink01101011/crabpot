// A private method is not dispatched: a subclass's public method of the same JS name does not
// replace it, and a subclass's own #m is a different method.
class Base extends Error {
  #m(): string { return 'base#m' }
  m(): string { return 'base.m' }
  callPrivate(): string { return this.#m() + '/' + this.m() }
}
class Sub extends Base {
  #m(): string { return 'sub#m' }
  m(): string { return 'sub.m' }
  callSub(): string { return this.#m() }
}
export function probe(): string {
  const s = new Sub('x')
  return JSON.stringify([s.callPrivate(), s.callSub()])
}
