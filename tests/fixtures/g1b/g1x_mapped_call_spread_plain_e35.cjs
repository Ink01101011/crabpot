function h(x, y, z) { return x + "-" + y + "-" + z; }
function g(a) { a = 'z'; return h(...arguments); }
exports.probe = function () { return g(1, 2); };
