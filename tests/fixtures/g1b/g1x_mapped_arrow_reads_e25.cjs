function g(a) { a = 3; var f = () => arguments[0]; return f(); }
exports.probe = function () { return g(1); };
