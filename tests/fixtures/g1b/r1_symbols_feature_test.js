var nativeGetSymbols = Object.getOwnPropertySymbols;
var getSymbols = !nativeGetSymbols ? function () { return []; } : function (object) { return nativeGetSymbols(object); };
export function probe() { var s = Symbol('k'); var o = { a: 1 }; o[s] = 2; var out = getSymbols(o); var which = Object.getOwnPropertySymbols ? 'native' : 'stub'; return [out.length, out[0] === s, which, nativeGetSymbols.name, nativeGetSymbols.length].join(' | '); }
