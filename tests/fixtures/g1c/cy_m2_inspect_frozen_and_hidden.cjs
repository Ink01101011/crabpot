function pass(x) { return x; }
var O = pass(Object);
exports.probe = function () {
  var a = { b: 1, 2: 'x', n: { m: [1, { k: null }] }, s: 'q' };
  console.log(a);
  console.log([a, { e: {} }]);
  console.log('%j|%s', { z: 2 }, { z: 3 });
  var f = Object.freeze({ fr: 1 });
  console.log(f, Object.isFrozen(f));
  var h = { v: 1 }; Object.defineProperty(h, 'hid', { value: 2, enumerable: false });
  console.log(h);
  console.error({ err: true });
  return 'done';
};
