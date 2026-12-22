class A {
  #a = this.f();
  #n = 10;
  f(): number { this.#n++; return 1 }
  get n(): number { return this.#n }
}
export function probe(): string {
  try { const a = new A(); return 'no throw ' + a.n } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}
