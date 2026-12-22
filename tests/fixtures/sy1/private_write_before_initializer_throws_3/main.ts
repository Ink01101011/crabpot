class B extends Error { constructor() { super('m'); this.init() } init(): void {} }
class S extends B {
  #v = 1;
  init(): void { this.#v = 2 }
  get v(): number { return this.#v }
}
export function probe(): string {
  try { return String(new S().v) } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}
