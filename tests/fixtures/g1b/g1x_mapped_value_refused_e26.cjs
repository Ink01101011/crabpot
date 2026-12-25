function g(a) { a = 2; return Object.keys(arguments).length + ":" + arguments[0]; }
exports.probe = function () { return g(1); };
