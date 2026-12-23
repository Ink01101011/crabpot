function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

function pass(x) { return x; }
var O = pass(Object);
exports.probe = function () {
  var d = { a: 1, get g() { return 2; } };
  return [T(function () { return O.getOwnPropertyDescriptor(d, 'a'); }), T(function () { return Object.getOwnPropertyDescriptor(d, 'g').enumerable; }),
    T(function () { return O.getOwnPropertyNames(d); }), T(function () { return O.keys(d); }), T(function () { return Object.isExtensible(d); })].join(' | ');
};
