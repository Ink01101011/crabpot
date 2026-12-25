function g(a) { a = 9; return arguments[0] + ":" + arguments.length; }
exports.probe = function () { return g(1); };
