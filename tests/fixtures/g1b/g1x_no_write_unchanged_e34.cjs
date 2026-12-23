function g(a, b) { return arguments[0] + ":" + arguments[1] + ":" + arguments.length; }
exports.probe = function () { return g(1, 2, 3); };
