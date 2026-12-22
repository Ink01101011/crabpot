function fill(xs) {
  for (var i = 0; i < xs.length; i++) { xs[i] = i + 1; }
  return xs.join('-');
}
function fill2(n) {
  var xs = new Array(n).fill(0);
  Object.freeze(xs);
  for (var i = 0; i < n; i++) { xs[i] = 9; }
  return xs.join('-');
}
exports.out = [fill([0, 0]), fill(Object.freeze([0, 0])), fill2(3)].join('|');
