function g(a, b) { b = 'B'; return Array.from(arguments).join(); }
exports.probe = function () { return g(1, 2, 3); };
