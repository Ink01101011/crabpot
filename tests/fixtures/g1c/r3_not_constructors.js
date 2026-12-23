// J105-G1C row 3 (neighbours): `new C()` of a value that is no constructor is V8's TypeError worded by the
// callee text; an arrow and a non-function too.
function make(C) { return new C(); }
export function probe() {
  var out = [];
  [() => 1, 5, undefined].forEach(function (v) {
    try { make(v); out.push('made'); } catch (e) { out.push(e.name + ': ' + e.message); }
  });
  return JSON.stringify(out);
}
