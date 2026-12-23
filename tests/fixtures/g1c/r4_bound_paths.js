// J105-G1C row 4: a bound function's own properties through keys, for-in, Object.assign, delete, `in` and entries.
export function probe() {
  function t() { return this; }
  var w = t.bind(1); w.x = 1; function f() {} f.x = 1;
  var out = [];
  var tries = [
    function () { return Object.keys(w); }, function () { var k = []; for (var i in w) k.push(i); return k; },
    function () { return Object.assign({}, w); }, function () { return delete w.x; }, function () { return 'x' in w; },
    function () { return 'name' in w; },
    function () { return w.x; },
    function () { w.y = 2; return Object.entries(w); }, function () { return JSON.stringify(w); }];
  tries.forEach(function (g) { try { out.push(JSON.stringify(g())); } catch (e) { out.push(e.name + ': ' + e.message); } });
  return JSON.stringify(out);
}
