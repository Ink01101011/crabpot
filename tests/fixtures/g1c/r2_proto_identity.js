// J105-G1C row 2: `Symbol.prototype` is one object: `Object.getPrototypeOf(symbol)`, read twice, through a
// variable holding `Symbol`, and its `constructor` is `Symbol`.
function protoOf(S) { return S.prototype; }
export function probe() {
  var s = Symbol.for('k');
  return JSON.stringify([Object.getPrototypeOf(s) === Symbol.prototype, Symbol.prototype === protoOf(Symbol),
    Symbol.prototype.constructor === Symbol, Object.getPrototypeOf(Symbol.prototype) === Object.prototype,
    Symbol.prototype.toString === Symbol.prototype.toString]);
}
