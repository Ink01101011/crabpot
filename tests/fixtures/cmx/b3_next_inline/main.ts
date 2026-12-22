class Box {
  v: number
  constructor() { this.v = 0 }
}
export function next(): number { return 99 }
export function probe(): string {
  const o: any = new Box()
  o.v = 5
  return JSON.stringify([o.v, next()])
}
