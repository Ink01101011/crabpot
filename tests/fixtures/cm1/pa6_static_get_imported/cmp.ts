// A class with a static getter answering a module-level sentinel, in its own module.
const ANY = { any: true }
export class Cmp {
  static get ANY() { return ANY }
  constructor(any: boolean) { this.target = any ? ANY : null }
  isAny() { return this.target === Cmp.ANY }
}
