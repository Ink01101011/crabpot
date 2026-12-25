exports.probe = function () {
  var a = Symbol('a'), b = Symbol(), c = Symbol.for('reg');
  var o = { x: 1 }; o[a] = 'A'; o[b] = [1]; o.y = 2; o[c] = { n: 1 };
  Object.defineProperty(o, Symbol('hidden'), { value: 1, enumerable: false });
  Object.defineProperty(o, Symbol('acc'), { get: function () { return 1; }, enumerable: true });
  console.log(o);
  console.log([o]);
  console.log(Object.freeze({ [Symbol.iterator]: 1, k: 'v' }));
  var cyc = { q: 1 }; Object.defineProperty(cyc, 'me', { value: cyc, enumerable: false });
  console.log('%j', cyc);
  var cyc2 = { q: 2 }; cyc2[Symbol('s')] = cyc2;
  console.log('%j', cyc2);
  console.log(cyc2);
  return 'done';
};
