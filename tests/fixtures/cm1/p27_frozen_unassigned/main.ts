// A frozen instance reads a member never assigned on it as undefined; `in` is false.
class Ice {
  constructor(full: boolean) { if (full) { this.v = 1 } Object.freeze(this) }
  read() { return this.v === undefined }
}
export function probe(): string {
  const a = new Ice(false), b = new Ice(true)
  return JSON.stringify([a.read(), b.read(), 'v' in a, 'v' in b, Object.isFrozen(a)])
}
