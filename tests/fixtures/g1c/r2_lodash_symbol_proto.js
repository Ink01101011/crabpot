// J105-G1C row 2: lodash `_baseToString` / `_cloneSymbol` / `_equalByTag`: `Symbol.prototype`'s toString and
// valueOf read once, then called on symbols through `.call`.
var symbolProto = Symbol ? Symbol.prototype : undefined;
var symbolToString = symbolProto ? symbolProto.toString : undefined;
var symbolValueOf = symbolProto ? symbolProto.valueOf : undefined;
export function probe() {
  var a = Symbol('a'), e = Symbol();
  return JSON.stringify([typeof symbolProto, symbolToString.call(a), symbolToString.call(e), symbolValueOf.call(a) === a,
    symbolValueOf.call(a) == symbolValueOf.call(a), symbolValueOf.call(a) === symbolValueOf.call(Symbol('a'))]);
}
