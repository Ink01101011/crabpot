function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

function pass(x) { return x; }
var O = pass(Object);
exports.probe = function () {
  var o = Object.freeze({ a: 1 }); o.a = 2; o.z = 1;
  var s = Object.seal({ a: 1 }); s.a = 3; s.b = 1; delete s.a;
  var e = Object.preventExtensions({ a: 1 }); e.b = 1;
  return [o.a, String(o.z), s.a, String(s.b), String(e.b), Object.isFrozen(o), Object.isSealed(s), Object.isExtensible(e)].join();
};
