class Th {
  then(res: (v: number) => void): void { res(7) }
}
class Tf {
  then: any
  constructor() { this.then = (res: (v: number) => void) => res(42) }
}
async function wrap(): Promise<any> { return new Tf() }
export async function probe(): Promise<string> {
  const a: any = await (new Th() as any)
  const b: any = await (new Tf() as any)
  const c: any = await wrap()
  return [a, b, c].join(',')
}
