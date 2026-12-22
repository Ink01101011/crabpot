function f() { return this === globalThis; }
function g() { return typeof this; }
exports.probe = function () { return [f(), g()].join(','); };
