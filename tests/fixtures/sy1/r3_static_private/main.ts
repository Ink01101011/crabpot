// Static private fields: the class itself only (not a subclass).
class Reg extends Error {
  static #count = 0
  static next(): number { Reg.#count++; return Reg.#count }
  static peek(o: any): string {
    try { return String(o.#count) } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
class SubReg extends Reg {}
export function probe(): string {
  return JSON.stringify([Reg.next(), Reg.next(), Reg.peek(Reg), Reg.peek(SubReg)])
}
