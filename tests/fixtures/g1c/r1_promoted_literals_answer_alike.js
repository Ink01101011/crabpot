// J105-G1C row 1 (neighbours): once a unit promotes every literal (rule P.3), the ordinary object
// reads answer as before: key order, JSON, spread, Object.assign, for-in, delete, `in`, entries.
var keep = Reflect;
export function probe() {
  var o = { b: 1, a: 2, 1: 'x', 0: 'y' };
  o.c = 3;
  delete o.b;
  var keys = [];
  for (var k in o) keys.push(k);
  var s = { ...o, d: 4 };
  var t = Object.assign({}, o, { e: 5 });
  return JSON.stringify([Object.keys(o), JSON.stringify(o), keys, Object.keys(s), Object.entries(t), 'a' in o, 'b' in o,
    Object.getPrototypeOf(o) === Object.prototype, typeof keep, o.hasOwnProperty('a'), String(o)]);
}
