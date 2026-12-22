class Cmp {
  static get ANY(): number { throw new Error('getter ran') }
  constructor() { this.v = 0 }
}
export function probe(): string {
  const o: any = new Cmp()
  try { o.ANY = 5; return JSON.stringify([o.ANY, Object.keys(o)]) } catch (e: any) { return 'threw:' + e.message }
}
