// J105-G1C row 2 (neighbour, loud as at the start): `symbol.valueOf()` called on the symbol is the core's refusal.
export function probe() {
  var s = Symbol('v');
  return JSON.stringify([s.valueOf() === s]);
}
