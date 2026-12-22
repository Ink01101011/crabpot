class Box {
  tag: string
  constructor(t: string) { this.tag = t }
  set(): void { this.mro = 1 }
}
export function probe(): string {
  const o: any = new Box('t')
  const before = 'mro' in o
  o.set()
  return JSON.stringify([before, 'mro' in o, Object.keys(o)])
}
