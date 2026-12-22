// A private accessor, method and static method reached through null, undefined or a primitive.
class A {
  get #g(): number { return 1 }
  #m(): void {}
  static #s(): void {}
  static g(o: any): string { try { return String(o.#g) } catch (e) { return (e as Error).message } }
  static m(o: any): string { try { return String(o.#m()) } catch (e) { return (e as Error).message } }
  static s(o: any): string { try { return String(o.#s()) } catch (e) { return (e as Error).message } }
}
export function probe(): string {
  return JSON.stringify([A.g(null), A.g(undefined), A.m(undefined), A.s(null), A.g(1), A.m('x'), A.g(new A())])
}
