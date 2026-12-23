exports.probe = function () {
  var t = Symbol.toStringTag, b = new ArrayBuffer(2), out = [];
  var vs = [new Map(), new Set(), new WeakMap(), new WeakSet(), b, new DataView(b), new Uint8Array(b), Promise.resolve(1)];
  for (var i = 0; i < vs.length; i++) { vs[i][t] = undefined; var w = (vs[i][t] = 5); out.push(w, vs[i][t], Object.prototype.toString.call(vs[i])); }
  return out.join('|');
};
