class Th {
  constructor() { this.then = (res: (v: number) => void) => res(42) }
}
export async function probe(): Promise<string> {
  const v: any = await (new Th() as any)
  return typeof v
}
