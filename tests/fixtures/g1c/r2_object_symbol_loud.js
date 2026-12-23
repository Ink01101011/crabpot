// J105-G1C row 2 (neighbour, loud as at the start): `Object(symbol)` is refused where it is made.
export function probe() {
  var s = Symbol('o');
  return JSON.stringify([Symbol.prototype.toString.call(Object(s))]);
}
