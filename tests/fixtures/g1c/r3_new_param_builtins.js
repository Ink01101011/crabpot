// J105-G1C row 3: `new C(...)` where C is a parameter holding a builtin constructor value (lodash
// `new Set(values)` with `Set = getNative(root, 'Set')`).
function make(C) { var a = Array.prototype.slice.call(arguments, 1); return a.length ? new C(a[0]) : new C(); }
export function probe() {
  var s = make(Set, [1, 1, 2, NaN, NaN]);
  var m = make(Map, [['k', 1]]);
  var e = make(Set);
  return JSON.stringify([s.size, s.has(2), m.get('k'), m.size, e.size, s instanceof Set, m instanceof Map,
    Object.prototype.toString.call(m), [...s]]);
}
