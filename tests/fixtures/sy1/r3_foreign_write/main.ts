// Writing #x of an object whose class did not declare it is V8's TypeError.
class A {
  #x = 1
  static write(o: any, v: number): string {
    try { o.#x = v; return 'ok ' + o.#x } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
export function probe(): string {
  return JSON.stringify([A.write(new A(), 5), A.write({}, 1), A.write([], 2)])
}
