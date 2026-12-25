// J105-G1C row 2: called on what is no symbol, each method is V8's TypeError; on `Symbol.prototype` itself too.
export function probe() {
  var P = Symbol.prototype;
  var out = [];
  var tries = [function () { return P.toString.call(1); }, function () { return P.valueOf.call('s'); },
    function () { return P.description; }, function () { return P[Symbol.toPrimitive].call({}); },
    function () { return P.toString(); }];
  tries.forEach(function (f) { try { out.push(String(f())); } catch (e) { out.push(e.name + ': ' + e.message); } });
  return JSON.stringify(out);
}
