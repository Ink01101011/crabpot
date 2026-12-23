function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

exports.probe = function () {
  var o = Object.freeze({ a: 1 });
  var r = [T(function () { o.a = 2; return o.a; }), T(function () { o.z = 1; return o.z; }), T(function () { delete o.a; return o.a; }),
    T(function () { o['a'] = 3; return o.a; }), T(function () { var k = 'q'; o[k] = 1; return o[k]; }), T(function () { return Object.isFrozen(o); })];
  var s = Object.seal({ a: 1 });
  r.push(T(function () { s.a = 3; s.b = 1; return [s.a, s.b]; }), T(function () { delete s.a; return s.a; }));
  var e = Object.preventExtensions({ a: 1 });
  r.push(T(function () { e.b = 1; return [e.a, e.b]; }));
  return r.join(' | ');
};
