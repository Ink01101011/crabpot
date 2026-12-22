// A member named `toString` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this.toString = 1 }
  read() { return this.toString }
}
export function probe(): string {
  return String(new Odd().read())
}
