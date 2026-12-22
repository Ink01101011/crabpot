// Class name and length: own name, a constructor's parameters before a default, a subclass's default constructor.
class A extends Error { constructor(a: number, b: string, c = 1, ...r: number[]) { super(String(a)) } }
class B extends A {}
class C extends A { constructor(x: number, y?: string, z: number | undefined = undefined) { super(x, 'y') } }
class D extends Error { static length = 7; static tag = 't' }
class E extends D {}
export function probe(): string {
  return JSON.stringify([A.name, A.length, B.name, B.length, C.length, D.length, E.length, E.name, Object.keys(D), Object.keys(E)])
}
