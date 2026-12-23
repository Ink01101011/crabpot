function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

exports.probe = function () {
  var a = Object.freeze([1, 2]); var d = Object.freeze({ a: 1 });
  var j = JSON.parse("{\"a\":1}"); Object.freeze(j);
  return [T(function () { a[0] = 9; a[5] = 1; return a; }), T(function () { d.a = 2; d.b = 3; return d; }), T(function () { j.a = 5; delete j.a; return j; })].join(" | ");
};
