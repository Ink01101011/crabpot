// J105-G1C row 2: the description getter and [Symbol.toPrimitive] called on symbols.
export function probe() {
  var P = Symbol.prototype;
  var get = Object.getOwnPropertyDescriptor(P, 'description').get;
  var s = Symbol('d');
  return JSON.stringify([get.call(s), get.call(Symbol()) === undefined, P[Symbol.toPrimitive].call(s, 'number') === s]);
}
