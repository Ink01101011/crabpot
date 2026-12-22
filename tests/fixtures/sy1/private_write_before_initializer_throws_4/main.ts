// A class whose field initializer runs code (checked writes): writes after construction, from the
// constructor, from a callback and a write that defines nothing new all behave as in JS.
class A {
  #log: string[] = [];
  #a = this.start();
  #b = 0;
  constructor() { this.#b = 10 }
  start(): number { this.#log.push('start'); return 1 }
  bump(): number { this.#b = this.#b + 1; [1, 2].forEach(x => { this.#b = this.#b + x }); return this.#b }
  log(): string[] { return this.#log }
}
export function probe(): string {
  const a = new A()
  return JSON.stringify([a.bump(), a.bump(), a.log(), Object.keys(a)])
}
