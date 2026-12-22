class Base extends Error {
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
}
class Sub extends Base {
  constructor() { super('s') }
  bump(): void { this.k = 2 }
}
export function probe(): string {
  const s = new Sub()
  try { s.bump(); return 'no throw' } catch (e: any) { return e.constructor.name + ':' + e.message }
}
