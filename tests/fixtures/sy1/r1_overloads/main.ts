// Method and constructor overload signatures are TypeScript only; the implementation runs.
class Box {
  v: string
  constructor(a: number)
  constructor(a: string, b?: string)
  constructor(a: number | string, b: string = '!') {
    this.v = String(a) + b
  }
  get(): string
  get(k: string): string
  get(k?: string): string {
    return k === undefined ? this.v : k + this.v
  }
  static make(): Box
  static make(n: number): Box
  static make(n?: number): Box {
    return new Box(n ?? 0)
  }
}
export function probe(): string {
  const a = new Box(1)
  const b = new Box('x', '?')
  return JSON.stringify([a.get(), a.get('k'), b.get(), Box.make().get(), Box.make(5).get(), Object.keys(a)])
}
