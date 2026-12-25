// J105-G1C row 3 (neighbour): `new C()` of a builtin function that is no constructor (`parseInt`) is V8's
// TypeError worded by the callee text, which the builtin value's `new` cannot word: a loud stop.
function make(C) { return new C('1'); }
export function probe() {
  try { make(parseInt); return 'made'; } catch (e) { return e.name + ': ' + e.message; }
}
