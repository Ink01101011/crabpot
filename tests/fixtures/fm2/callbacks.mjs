// J105-FM2 row 3: function values and builtin functions passed to a builtin that calls back.
function apply(xs, f) { return xs.map(f); }
function keep(xs, test) { return xs.filter(test); }
function total(xs, add, start) { return xs.reduce(add, start); }
function plus(a, b) { return a + b; }
function idx(v, i) { return v + '@' + i; }
function order(xs, cmp) { return xs.slice().sort(cmp); }
export function probe() {
  const one = (v) => v * 2;
  function three(v, i, all) { return v + i + all.length; }
  const r = [
    apply([1, 2, 3], one).join('|'),
    apply([1, 2, 3], three).join('|'),
    apply([7, 8], idx).join('|'),
    keep([0, 1, 2, 3], function (v) { return v % 2; }).join('|'),
    total([1, 2, 3], plus, 10),
    order([3, 1, 2], (a, b) => b - a).join('|'),
    ['1', '2', '3'].map(parseInt).join('|'),
    ['1.5', 'x', '07'].map(Number).join('|'),
    [1, null, 'a'].map(String).join('|'),
    ['3.5px', '.5'].map(parseFloat).join('|'),
    ['1', 'x'].map(isNaN).join('|'),
    [1, Infinity].map(isFinite).join('|'),
  ];
  return r.join(',');
}
