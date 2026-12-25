function h(x, y) { return x + y; }
function g(a) { a = 7; return h.apply(null, arguments); }
exports.probe = function () { return g(1, 2); };
