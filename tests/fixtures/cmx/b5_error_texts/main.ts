class A extends Error {
  k: number
  constructor(m?: string) { super(m); this.k = 1; Object.freeze(this) }
}
class B extends Error {
  k: number
  constructor(m: string) { super(m); this.name = 'HttpError'; this.k = 1; Object.freeze(this) }
}
class C extends Error {
  k: number
  constructor(m: string) { super(m); this.name = ''; this.k = 1; Object.freeze(this) }
}
class D extends Error {
  k: number
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
  toString(): string { return 'custom' }
}
class Named extends Error {
  constructor(m: string) { super(m); this.name = 'BaseE' }
}
class E extends Named {
  k: number
  constructor(m: string) { super(m); this.k = 1; Object.freeze(this) }
}
function attempt(e: any): string {
  const out: string[] = []
  try { e.k = 2 } catch (x: any) { out.push(x.constructor.name + ':' + x.message) }
  try { e.z = 2 } catch (x: any) { out.push(x.constructor.name + ':' + x.message) }
  return out.join('|')
}
export function probe(): string {
  return [new A('s'), new A(), new B('nf'), new B(''), new C('m'), new D('m'), new E('m')].map(attempt).join('\n')
}
