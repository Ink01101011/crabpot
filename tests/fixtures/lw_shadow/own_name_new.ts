// `new` of a function expression's own name is the function itself, and `new` of a caught value's name the value.
const L: any = function Map(this: any, n: any): void { this.n = n; this.next = n > 0 ? new (Map as any)(n - 1) : null; };
const E: any = function Error(this: any, x: any): any { if (x) return new (Error as any)(0); this.message = 'own'; };
const D: any = function Date(this: any, x: any): any { if (x) return new (Date as any)(0); this.t = 't'; };
function caught(): any {
  try { throw new TypeError('t'); } catch (WeakRef: any) {
    try { return typeof new WeakRef({}); } catch (e: any) { return e.message; }
  }
}
export function probe(): string {
  const l = new L(2);
  return JSON.stringify([
    l.n, l.next.next.n, l.next instanceof L, l.next instanceof Map, new E(1).message, new D(1).t, caught(), new Map([[1, 2]]).size,
  ]);
}
