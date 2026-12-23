function pass(x) { return x; }
var O = pass(Object);
exports.probe = function () {
  var g = { a: 1 };
  Object.defineProperty(g, 'get', { get: function () { return 1; }, enumerable: true });
  Object.defineProperty(g, 'set', { set: function (v) {}, enumerable: true });
  Object.defineProperty(g, 'both', { get: function () { return 1; }, set: function (v) {}, enumerable: true });
  Object.defineProperty(g, 'hiddenGet', { get: function () { return 1; } });
  console.log(g);
  console.log(Object.freeze({}), Object.seal({ 'a-b': 1, 2: 'two', 1: 'one', z: [1, 2] }));
  console.log([Object.freeze({ deep: { deeper: { deepest: Object.freeze({ x: 1 }) } } })]);
  var ro = { k: 'v' }; Object.defineProperty(ro, 'ro', { value: 'r', enumerable: true, writable: false });
  console.log(ro, Object.preventExtensions({ p: null, u: undefined }));
  var t = { n: 1 }; Object.defineProperty(t, 'toString', { value: function () { return 'custom'; } });
  console.log('%s|%s', t, Object.freeze({ q: 1 }));
  var c = Object.seal({ name: 'c', self: null }); c.self = c;
  console.log('%j', c);
  console.log(c);
  var w = { w: 1 }; Object.defineProperty(w, 'h', { value: { inner: 1 }, enumerable: false });
  console.log({ wrap: w, list: [w, w] });
  return 'done';
};
