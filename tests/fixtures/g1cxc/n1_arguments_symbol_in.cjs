exports.probe = function () { return (function () { var a = arguments; return [Symbol.iterator in a, Symbol.toStringTag in a].join(); })(1, 2); };
