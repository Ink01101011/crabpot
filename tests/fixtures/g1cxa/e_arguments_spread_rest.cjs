function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
var dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// E1: into `arguments`, a spread, a rest parameter, an extra argument, a reassigned function.
function viaArguments(o) { return hide(arguments[0]); }
function viaRest(...xs) { return hide(xs[0]); }
function extra() { return arguments.length > 0 ? hide(arguments[0]) : null; }
var swap = function (o) { return o.x; };
swap = function (o) { return hide(o); };
exports.probe = function () {
  var a = { x: 1 }, b = { x: 1 }, c = { x: 1 }, d = { x: 1 }, e = { x: 1 };
  viaArguments(a); viaRest(b); extra(c); swap(d); hide(...[e]);
  return T(function () { return [show(a), show(b), show(c), show(d), show(e)]; });
};
