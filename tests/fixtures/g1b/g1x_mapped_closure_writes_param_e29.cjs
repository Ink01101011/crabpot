function g(a) { var set = function () { a = 4; }; set(); return arguments[0]; }
exports.probe = function () { return g(1); };
