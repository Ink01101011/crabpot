function add(a, b) { return a + b; }
const notFn = 5;
function err(e) { return e.name + ': ' + e.message; }
export function probe() {
  const r = [];
  r.push((function (x, y) { return x + ':' + y; })(1));
  r.push((function () { return 'none'; })(1, 2, 3));
  const k = (function () { let n = 0; return function () { n += 1; return n; }; })();
  k(); r.push(k());
  r.push((0, add)(2, 3));
  try { (0, notFn)(1); } catch (e) { r.push(err(e)); }
  return r.join(',');
}
