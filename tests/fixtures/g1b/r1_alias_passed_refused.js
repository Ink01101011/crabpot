var arrayProto = Array.prototype;
function keysOf(o) { return Object.keys(o).length; }
export function probe() { return String(keysOf(arrayProto)); }
