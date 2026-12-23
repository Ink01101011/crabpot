function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

exports.probe = function () {
  var s = Symbol("w");
  return [T(function () { s.x = 1; return s.x; }), T(function () { Symbol.prototype.y = 2; s.y = 9; return s.y; })].join(" | ");
};
