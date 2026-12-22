// A member named `constructor` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this.constructor = 1 }
  read() { return this.constructor }
}
export function probe(): string {
  return String(new Odd().read())
}
