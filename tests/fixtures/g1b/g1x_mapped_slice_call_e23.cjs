function g(a, b) { b += 10; return Array.prototype.slice.call(arguments).join() + "|" + Array.prototype.slice.call(arguments, 1).join(); }
exports.probe = function () { return g(1, 2, 3); };
