function g(a) { a = 'x'; var r = []; for (var i = 0; i < arguments.length; i++) r.push(arguments[i]); return r.join(); }
exports.probe = function () { return g(1, 2, 3); };
