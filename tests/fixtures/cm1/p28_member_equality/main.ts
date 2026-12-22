// A member holding a shared sentinel object compared by identity, and a nullish member.
const ANYTHING = { any: true }
class Cmp {
  constructor(any: boolean) { this.target = any ? ANYTHING : { any: true }; this.opt = null }
  isAny() { return this.target === ANYTHING }
  fallback() { return this.opt ?? 'none' }
}
export function probe(): string {
  return JSON.stringify([new Cmp(true).isAny(), new Cmp(false).isAny(), new Cmp(true).fallback()])
}
