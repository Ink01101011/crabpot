// The members of `Number`, `process` and `Object.prototype` where the name is a function expression's own.
const N: any = function Number(): any { return [Number.MAX_SAFE_INTEGER, Number.NEGATIVE_INFINITY, Number.NaN].map((v) => typeof v).join(); };
const P: any = function process(): any { return [typeof process.pid, typeof process.env, typeof process.argv].join(); };
const O: any = function Object(x: any): any { return Object.prototype === x; };
export function probe(): string {
  return JSON.stringify([N(), P(), O(O.prototype), typeof Number.NaN, typeof process.pid]);
}
