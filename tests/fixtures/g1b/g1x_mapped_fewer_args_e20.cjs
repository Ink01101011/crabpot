function g(a, b) { b = 5; return arguments.length + ":" + arguments[1] + ":" + b; }
exports.probe = function () { return g(1); };
