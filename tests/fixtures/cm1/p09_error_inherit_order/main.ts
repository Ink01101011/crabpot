// Inheritance: a base Error class assigns `a`; a subclass assigns `b`, then `a` again; the
// subclass reads the base's member. Key order is a, b.
class BaseErr extends Error {
  constructor(m: string) { super(m); this.a = 1 }
}
class SubErr extends BaseErr {
  constructor(m: string) { super(m); this.b = 2; this.a = 3 }
  both() { return this.a + this.b }
}
export function probe(): string {
  const e = new SubErr('m')
  return JSON.stringify([Object.keys(e), e.both(), e.a, e.message, e instanceof BaseErr])
}
