function g(a, b) { a++; return [...arguments].join(); }
exports.probe = function () { return g(1, 2, 3); };
