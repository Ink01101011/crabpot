// The name of a function expression is the function itself inside it, whatever binding of the module has the name.
function twice(n: number): string { return 'module ' + n * 2; }
function* steps(): any { yield 'module'; }
class Box { static size = 7; static make(): string { return 'module make'; } v = 'module v'; }
class Plain { v = 'module v'; }
const LIMIT = 5;
const TABLE: any = Object.freeze({ a: 'module a' });
const words = ['module w'];
const T: any = function twice(n: any): any { return n === 0 ? 'own' : twice(n - 1) + n; };
const B: any = function twice(n: any): any { return Array.isArray(n) ? n.map(twice).join() : 'own ' + n; };
const G: any = function steps(n: any): any { return n ? steps(0) : 'own'; };
const C: any = function Box(this: any, n: any): any { if (n) return new (Box as any)(0); this.v = 'own v'; };
const I: any = function Box(x: any): any { return [x instanceof Box, typeof (Box as any).size, typeof (Box as any).make, Box === x].join(); };
const D: any = function Plain(n: any): any { return n ? (Plain as any)(0) : 'own'; };
const L: any = function LIMIT(): any { return typeof LIMIT; };
const O: any = function TABLE(): any { return [typeof TABLE, typeof TABLE.a].join(); };
const W: any = function words(): any { return [typeof words, words.length].join(); };
const P: any = function twice(f: any): any { const g = (twice: any) => twice(3); return g(f) + typeof twice; };
export function probe(): string {
  const local: any = function local(n: any): any { return n === 0 ? 'own' : local(n - 1) + n; };
  return JSON.stringify([
    T(2), twice(2), B([1, 2]), G(1), [...steps()], C(1).v, new Box().v, I(new Box()), I(I), D(1), new Plain().v,
    L(), LIMIT, O(), TABLE.a, W(), words.length, P((n: any) => 'inner ' + n), Box.make(), Box.size, local(2),
  ]);
}
