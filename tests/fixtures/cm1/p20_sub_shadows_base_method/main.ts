// A subclass member named like a method of its base class stays refused.
class BaseErr extends Error {
  constructor(m: string) { super(m) }
  info() { return 'base' }
}
class SubErr extends BaseErr {
  constructor(m: string) { super(m); this.info = 'own' }
  read() { return this.info }
}
export function probe(): string {
  return String(new SubErr('m').read())
}
