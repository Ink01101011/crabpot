// A member named `__dict__` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this.__dict__ = 1 }
  read() { return this.__dict__ }
}
export function probe(): string {
  return String(new Odd().read())
}
