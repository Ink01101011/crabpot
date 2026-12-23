function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

exports.probe = function () {
  var o = Object.freeze({ a: 1, b: 10 }); var k = "b";
  var s = Object.seal({ a: 1 });
  return [T(function () { return [o.a++, o.a]; }), T(function () { return [++o[k], o[k]]; }), T(function () { o.a += 5; return o.a; }),
    T(function () { return [o.c = 3, o.c]; }), T(function () { return [s.a++, s.a, (s.z = 2), s.z]; }), T(function () { return [delete o.a, delete o.nope, delete s.a]; })].join(" | ");
};
