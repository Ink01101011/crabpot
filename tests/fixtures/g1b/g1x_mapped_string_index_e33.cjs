function g(a) { a = 8; return arguments["0"] + ":" + arguments[0.0]; }
exports.probe = function () { return g(1); };
