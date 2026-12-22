// A member named `class` (an Object.prototype, Python or runtime name) stays refused.
class Odd {
  constructor() { this.class = 1 }
  read() { return this.class }
}
export function probe(): string {
  return String(new Odd().read())
}
