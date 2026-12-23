function Q(xs) { this.d = []; for (var i = 0; i < xs.length; i++) this.add(xs[i]); }
Q.prototype.add = Q.prototype.push = function (v) { this.d.push(v); return this; };
function R() {}
R.prototype = Object.create(Q.prototype);
exports.probe = function () {
  var out = [];
  for (var i = 0; i < 2; i++) { var q = new Q([1, 2]), r = q; r.push(3 + i); out.push(q.d.join('-'), r === q.push(9), q.d.length); }
  var own = { n: 0, push: function (a, b) { this.n += a + (b || 0); return this.n; } }, z = own;
  out.push(own.push(2, 3), z.push(1), z.n, [1].push(5));
  return out.join('|');
};
