function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function pass(x) { return x; }
var O = pass(Object);

exports.probe = function () {
  var log = [];
  var p = {}; Object.defineProperty(p, "ro", { value: 1, writable: false });
  Object.defineProperty(p, "go", { get: function () { return 2; } });
  Object.defineProperty(p, "st", { get: function () { return 3; }, set: function (v) { log.push(v); } });
  var o = Object.create(p);
  var r = [T(function () { o.ro = 9; return [o.ro, Object.keys(o)]; }), T(function () { o.go = 9; return [o.go, Object.keys(o)]; }),
    T(function () { o.st = 9; return [o.st, log, Object.keys(o)]; }), T(function () { o.fresh = 1; return Object.keys(o); })];
  var q = {}; Object.defineProperty(q, "own", { value: 1, writable: false, configurable: false, enumerable: true });
  Object.defineProperty(q, "acc", { get: function () { return 4; }, configurable: true, enumerable: true });
  r.push(T(function () { q.own = 2; delete q.own; return q.own; }), T(function () { q.acc = 5; return q.acc; }), T(function () { delete q.acc; return q.acc; }));
  var n = Object.preventExtensions(Object.create(null));
  r.push(T(function () { n.x = 1; return n.x; }));
  return r.join(" | ");
};
