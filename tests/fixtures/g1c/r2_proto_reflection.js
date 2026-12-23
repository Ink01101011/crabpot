// J105-G1C row 2: `Symbol.prototype`'s own keys, their flags, JSON, Object.keys and its tag.
export function probe() {
  var P = Symbol.prototype;
  var keys = Reflect.ownKeys(P).map(function (k) { return typeof k === 'symbol' ? k.toString() : k; });
  var flags = Reflect.ownKeys(P).map(function (k) {
    var d = Object.getOwnPropertyDescriptor(P, k);
    return [d.writable, d.enumerable, d.configurable, typeof d.get];
  });
  return JSON.stringify([keys, flags, Object.keys(P), JSON.stringify(P), Object.prototype.toString.call(P),
    P[Symbol.toStringTag], Object.getOwnPropertyNames(P), P.hasOwnProperty('toString'), 'valueOf' in P]);
}
