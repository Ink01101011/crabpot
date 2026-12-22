// A private name spelled like the compiler's own prefix is still a private field of its own.
class P {
  #_js_p_x = 1
  #x = 2
  sum(): number { return this.#_js_p_x + this.#x }
}
export function probe(): string {
  const p = new P()
  return JSON.stringify([p.sum(), Object.keys(p)])
}
