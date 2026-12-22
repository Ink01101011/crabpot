// J105-FM2 row 2: function expressions that read no `this` or `arguments`, as values and callees.
var dot = function dot(prefix, key) { return prefix + '.' + key; };
var gens = {
  brackets: function brackets(prefix) { return prefix + '[]'; },
  comma: 'comma',
  indices: function (prefix, key) { return prefix + '[' + key + ']'; }
};
var fact = function f(n) { return n <= 1 ? 1 : n * f(n - 1); };
var shadow = function g(g) { return g; };
var pair = { 0: 'zero', 1: 'one' };
function outer(xs) {
  var add = function (a, b) { return a + b; };
  var mapped = xs.map(function (x, i) { return x * 10 + i; });
  var odd = xs.filter(function (x) { return x % 2; });
  var sorted = xs.slice().sort(function (a, b) { return b - a; });
  return [add(1, 2), mapped.join('|'), mapped.reduce(function (s, v) { return s + v; }, 0), odd.join('|'), sorted.join('|')];
}
export function probe() {
  return [dot('a', 'b'), gens.brackets('p'), gens.indices('p', 3), fact(5), typeof fact, shadow(7),
    pair[0] + pair['1'], Object.keys(pair).join('|'), outer([1, 2, 3]).join(';')].join(',');
}
