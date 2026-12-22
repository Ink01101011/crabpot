// A member named `__proto__` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this.__proto__ = 1 }
  read() { return this.__proto__ }
}
export function probe(): string {
  return String(new Odd().read())
}
