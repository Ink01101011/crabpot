class Base extends Error {
  k: number
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
  bump(): void { this.k = 2 }
}
export function probe(): string {
  const s = new Base('s')
  try { s.bump(); return 'no throw' } catch (e: any) { return e.constructor.name + ':' + e.message }
}
