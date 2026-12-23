// J105-G1C row 5: events' test captures a warning: `console.warn = fn`, a static `console.warn(w)` call (here and
// through `console && console.warn`), the function read back, `this`, and the original assigned back.
function emitWarning(w) { if (console && console.warn) console.warn(w); }
export function probe() {
  var got = [];
  var orig = console.warn;
  var mine = function (w, extra) { got.push([w, extra === undefined, this === console]); return 7; };
  console.warn = mine;
  emitWarning('a');
  var r = console.warn('b', 1);
  var same = console.warn === mine;
  console.warn = orig;
  var back = console.warn === orig;
  var log = console.log;
  console.log = function () { got.push('log'); };
  console.log('x');
  console.log = log;
  return JSON.stringify([got, r, same, back]);
}
