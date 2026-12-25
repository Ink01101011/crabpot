// The name of a function expression is the function itself inside it, whatever builtin has the name.
const S: any = function String(n: any): any { return n === 0 ? 'z' : String(n - 1) + n; };
const O: any = function Object(x: any): any { return typeof Object.keys + ',' + (Object === x); };
const E: any = function Error(x: any): any { return x instanceof Error; };
const A: any = function Array(x: any): any { return [x instanceof Array, typeof (Array as any).isArray, Array === x].join(); };
const N: any = function NaN(x: any): any { return typeof NaN + (NaN === x); };
const U: any = function undefined(x: any): any { return [x == undefined, typeof undefined, x !== undefined].join(); };
const M: any = function exports(): any { return typeof exports; };
const P: any = function parseInt(s: any): any { return s === 'x' ? 'rec' : s + parseInt('x'); };
const I: any = function (x: any): any {
  const g = (Object: any) => Object.keys(x);
  return g({ keys: () => 'inner' }) + Object.keys(x);
};
export function probe(): string {
  return JSON.stringify([
    S(3), String(5), O(O), O(1), E(new Error('a')), E(new TypeError('b')), A([1]), A(A), N(N), N(1),
    U(null), U(U), M(), ['1', '2'].map(P).join(), parseInt('7'), I({ a: 1 }),
  ]);
}
