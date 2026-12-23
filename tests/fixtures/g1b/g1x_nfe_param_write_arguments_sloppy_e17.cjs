var o = {};
o.go = function go(a) { a = 9; return arguments[0] + ":" + arguments.length; };
exports.probe = function () { return o.go(1); };
