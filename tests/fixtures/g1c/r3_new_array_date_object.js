// J105-G1C row 3 (neighbours): `new C(...)` of the Array, Object and Date values through a parameter.
function build(C, x, y) { return y === undefined ? new C(x) : new C(x, y); }
export function probe() {
  var holes = build(Array, 3);
  var pair = build(Array, 'a', 'b');
  var o = build(Object, undefined);
  var d = build(Date, 0);
  return JSON.stringify([holes.length, 0 in holes, pair, typeof o, Object.keys(o), d.getTime(), d instanceof Date]);
}
