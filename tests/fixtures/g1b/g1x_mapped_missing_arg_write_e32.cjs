function g(a, b) { b = 5; var r = []; for (var i = 0; i < 2; i++) r.push(String(arguments[i])); return r.join(); }
exports.probe = function () { return g(1); };
