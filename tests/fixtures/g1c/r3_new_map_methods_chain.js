// J105-G1C row 3: a builtin made through a variable answers its methods and its prototype as one made
// directly.
var Ctor = typeof Map === 'function' ? Map : null;
function make(C) { return new C([[1, 'a'], [2, 'b']]); }
export function probe() {
  var m = make(Ctor);
  var keys = [];
  m.forEach(function (v, k) { keys.push(k + v); });
  return JSON.stringify([keys, Object.getPrototypeOf(m) === Map.prototype, m.delete(1), m.size, Array.from(m.values())]);
}
