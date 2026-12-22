// A base Error class reads a member only its subclass assigns: refused in the base.
class BaseErr extends Error {
  constructor(m: string) { super(m) }
  show() { return this.detail }
}
class SubErr extends BaseErr {
  constructor(m: string) { super(m); this.detail = 'd' }
}
export function probe(): string {
  return String(new SubErr('m').show())
}
