// J105-G1C row 1 (neighbour): a default data descriptor through the value is an ordinary write on any
// object, a `JSON.parse` result too (rule R's exact case).
function define(R, o) { R.defineProperty(o, 'k', { value: 1, writable: true, enumerable: true, configurable: true }); return o; }
export function probe() {
  var o = define(Reflect, JSON.parse('{"a":1}'));
  return JSON.stringify([Object.keys(o), o.k, JSON.stringify(o)]);
}
