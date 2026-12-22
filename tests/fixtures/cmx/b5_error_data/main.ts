class C extends Error {
  k: number
  constructor(m: string) { super(m); this.name = 5 as any; this.k = 1; Object.freeze(this) }
}
class E extends Error {
  k: number
  get name(): string { return 'G' }
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
}
class F extends Error {
  k: number
  constructor(m?: string) { super(m); this.message = 7 as any; this.k = 1; Object.freeze(this) }
}
class H extends Error {
  k: number
  constructor(m: string) { super(m); this.name = undefined as any; this.k = 1; Object.freeze(this) }
}
class S extends Error {
  k: number
  static get name(): string { return 'St' }
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
}
function attempt(e: any): string {
  try { e.k = 2; return 'no throw' } catch (x: any) { return x.constructor.name + ':' + x.message }
}
export function probe(): string {
  return [new C('m'), new E('m'), new F(), new H('m'), new S('m')].map(attempt).join('\n')
}
