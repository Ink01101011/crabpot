var root = global;
var P = root.Promise, W = root.WeakMap;
var toStr = Object.prototype.toString;
exports.probe = function () {
  return [typeof P, typeof W, P.name, P.length, W.name, W.length, toStr.call(P.resolve()), toStr.call(P.reject(1).catch(function () {})),
    P.resolve.length, typeof P.all, typeof P.race, typeof P.allSettled, P === root.Promise, W === root.WeakMap].join();
};
