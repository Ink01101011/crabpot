function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);
class C { constructor() { this.a = 1; } get g() { return 1; } set h(v) { this.hv = v; } }
exports.probe = function () {
  var c = Object.freeze(new C());
  var d = new C(); Object.defineProperty(d, "r", { value: 1, writable: false, configurable: false, enumerable: true });
  var e = Object.seal(new C()); var f = Object.preventExtensions(new C()); var g = new C();
  return [T(function () { c.a = 2; return c.a; }), T(function () { c.z = 1; return c.z; }), T(function () { c.g = 3; return c.g; }),
    T(function () { d.r = 2; return d.r; }), T(function () { d.g = 5; return d.g; }),
    T(function () { e.a = 7; e.b = 1; return [e.a, e.b]; }), T(function () { f.b = 1; f.a = 3; return [f.a, f.b]; }),
    T(function () { g.g = 4; return [g.g, Object.keys(g)]; }), T(function () { g.h = 4; return [g.hv, Object.keys(g)]; })].join(" | ");
};
