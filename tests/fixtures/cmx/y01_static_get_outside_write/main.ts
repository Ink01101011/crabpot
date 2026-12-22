const st = { reads: 0 }
class Cmp {
  static get ANY(): number { st.reads += 1; return 1 }
  constructor() { this.v = 0 }
}
export function probe(): string {
  const o: any = new Cmp()
  o.ANY = 5
  const k: any = Cmp
  return JSON.stringify([st.reads, o.ANY, Object.keys(o), 'ANY' in o])
}
