// J105-G1C row 5: events `events[type] = listener`: a write whose key is a parameter, given a symbol its
// caller made, on an `Object.create(null)` table and on a plain literal.
function put(o, k, v) { o[k] = v; return o; }
export function probe() {
  var s = Symbol('evt');
  var table = put(Object.create(null), s, 1);
  put(table, 'str', 2);
  var plain = put({ a: 0 }, s, 3);
  return JSON.stringify([table[s], plain[s], Object.keys(table), Object.keys(plain), JSON.stringify(plain),
    Reflect.ownKeys(table).length, Object.getOwnPropertySymbols(plain).length, s in table, 'a' in plain]);
}
