var fr = Object.freeze({ x: 1 });
var xs = Object.freeze([0, 0, 0]);
fr.x = 2;
fr['y'] = 3;
fr.x++;
for (var i = 0; i < xs.length; i++) { xs[i] = i + 1; }
var ys = [0, 0, 0];
for (var j = 0; j < ys.length; j++) { ys[j] = j + 1; }
var s = 'str';
s.length = 1;
exports.out = [fr.x, fr.y, xs.join('-'), ys.join('-'), s.length].join();
