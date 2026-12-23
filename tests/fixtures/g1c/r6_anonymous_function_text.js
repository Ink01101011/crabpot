// J105-G1C (lodash `baseRest` / `toSource`): the text of an anonymous function expression, as V8 prints it.
var named = function (a, b) { return a + b; };
export function probe() {
  var list = [function (x) { return x; }, async function () {}];
  return JSON.stringify([String(named), named.name, list.map(function (f) { return String(f); }), '' + list[0],
    (function () { return 1; }).toString(), Function.prototype.toString.call(named)]);
}
