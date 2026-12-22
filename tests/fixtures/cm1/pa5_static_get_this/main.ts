// Row A: a static getter that reads `this` stays refused.
class Cmp {
  static get ANY() { return this.name }
}
export function probe(): string {
  return String(Cmp.ANY)
}
