// A field initializer calls a method that writes a private field declared later (no brand yet).
class A {
  #a = this.f();
  #b = 0;
  f(): number { this.#b = 5; return 1 }
  get b(): number { return this.#b }
}
export function probe(): string {
  try { const a = new A(); return 'no throw ' + a.b } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}
