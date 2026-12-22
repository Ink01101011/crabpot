// Object.freeze does not reach private fields: they stay writable; a public write throws.
class F {
  #n = 0
  pub = 1
  bump(): number { this.#n++; return this.#n }
  setPub(): string {
    try { this.pub = 2; return 'wrote' } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
export function probe(): string {
  const f = Object.freeze(new F())
  return JSON.stringify([f.bump(), f.bump(), f.setPub()])
}
