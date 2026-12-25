var arrayProto = Array.prototype;
var splice = arrayProto.splice;
function remove(data, index) { var last = data.length - 1; if (index == last) { data.pop(); } else { splice.call(data, index, 1); } return data; }
export function probe() { return JSON.stringify([remove([1, 2, 3], 0), remove([1, 2, 3], 2), remove(['a', 'b', 'c', 'd'], 1)]); }
