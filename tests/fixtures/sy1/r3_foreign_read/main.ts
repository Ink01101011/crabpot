// Reading #x of an object whose class did not declare it is V8's TypeError.
class A {
  #x = 1
  static read(o: any): string {
    try { return String(o.#x) } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
class B { #x = 2 }
export function probe(): string {
  return JSON.stringify([A.read(new A()), A.read({}), A.read(new B()), A.read(1), A.read('s')])
}
