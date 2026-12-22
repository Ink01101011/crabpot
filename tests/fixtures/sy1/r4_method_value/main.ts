// A private method read as a value stays refused (FM's method-value rules).
class V {
  #m(): number { return 1 }
  get(): () => number { return this.#m }
}
export function probe(): string {
  return String(new V().get()())
}
