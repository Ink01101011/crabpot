function E() {}
E.prototype.go = function go(type, x) { if (type === 'n') x = 'changed'; var a = []; for (var i = 1; i < arguments.length; i++) a.push(arguments[i]); return a.join(); };
exports.probe = function () { var e = Object.create(E.prototype); return e.go('n', 'orig', 'z'); };
