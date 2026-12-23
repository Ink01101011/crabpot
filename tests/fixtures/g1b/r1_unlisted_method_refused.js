var arrayProto = Array.prototype;
var map = arrayProto.map;
export function probe() { return JSON.stringify(map.call([1, 2], function (x) { return x * 2; })); }
