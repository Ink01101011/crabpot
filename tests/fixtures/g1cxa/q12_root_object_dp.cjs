function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

var root = typeof global == 'object' && global;
exports.probe = function () {
  var o = { a: 1 };
  return T(function () { root.Object.defineProperty(o, 'x', { value: 1 }); return [Object.keys(o), o.x]; });
};
