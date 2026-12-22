class Th {
  constructor() { this.then = (res: (v: number) => void) => res(42) }
}
async function wrap(): Promise<any> { return new Th() }
export async function probe(): Promise<string> {
  const v: any = await wrap()
  return typeof v
}
