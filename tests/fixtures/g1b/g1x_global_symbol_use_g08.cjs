var root = global;
var Sym = root.Symbol;
exports.probe = function () { var s = Sym('x'); return [typeof s, String(s.description), Sym.iterator === Symbol.iterator].join(); };
