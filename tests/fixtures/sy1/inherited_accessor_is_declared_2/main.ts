// A base's accessor written and read through `this` in a subclass's constructor and methods, a
// getter alone (V8's TypeError on write), and one two classes up the chain.
class A extends Error {
  _n = 0
  get n(): number { return this._n }
  set n(x: number) { this._n = x + 100 }
  get ro(): number { return 1 }
}
class B extends A {}
class C extends B {
  constructor() { super('c'); this.n = 1 }
  bump(): number { this.n += 1; return this.n }
  tryRo(): string { try { (this as any).ro = 2; return 'no' } catch (e) { return (e as Error).constructor.name } }
}
export function probe(): string {
  const c = new C()
  return JSON.stringify([c.n, c.bump(), c.tryRo(), Object.keys(c)])
}
