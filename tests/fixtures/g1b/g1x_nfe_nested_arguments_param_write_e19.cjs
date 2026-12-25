var o = {};
o.go = function go(a) { a = 9; var inner = function () { return arguments.length; }; return arguments[0] + ":" + inner(1, 2); };
exports.probe = function () { return o.go(1); };
