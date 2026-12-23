var arrayProto = Array.prototype;
var splice = arrayProto.splice;
function f(arrayProto) { return arrayProto.splice; }
export function probe() { return [f({ splice: 7 }), typeof splice].join(' | '); }
