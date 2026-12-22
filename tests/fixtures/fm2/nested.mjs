// J105-FM2 row 4: nested function declarations (hoisted, live reads, recursion) and callbacks a
// builtin runs at once inside a loop (they may assign the iteration's bindings).
function outer(x) {
  const early = twice(x);
  let seen = 'before';
  function twice(y) { return y * 2; }
  function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
  function look() { return seen; }
  const first = look();
  seen = 'after';
  return [early, fib(10), first, look()].join(':');
}
function minOf(sets) {
  const out = [];
  for (let i = 0; i < sets.length; ++i) {
    let low = null;
    let high = null;
    sets[i].forEach((v) => {
      if (low === null || v < low) { low = v; }
      if (high === null || v > high) { high = v; }
    });
    out.push(i + '=' + low + '..' + high);
  }
  return out.join(' ');
}
function picks(rows) {
  const out = [];
  for (let i = 0; i < rows.length; i++) {
    out.push(rows[i].filter(function (d) { return d > i; }).length);
  }
  return out.join(',');
}
export function probe() {
  return [outer(4), minOf([[3, 1, 2], [9], []]), picks([[0, 1, 2], [0, 1, 2], [5]])].join(' | ');
}
