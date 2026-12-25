// J105-G1C row 2 (neighbour, loud as at the start): a method of a symbol read as a value is refused.
export function probe() {
  var s = Symbol('w');
  return JSON.stringify([s.toString === Symbol.prototype.toString]);
}
