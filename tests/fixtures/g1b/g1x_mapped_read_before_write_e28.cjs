function g(a) { var x = arguments[0]; a = 5; return x + ":" + arguments[0]; }
exports.probe = function () { return g(1); };
