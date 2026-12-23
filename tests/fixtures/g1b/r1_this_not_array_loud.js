var splice = Array.prototype.splice;
export function probe() { var o = { length: 2, 0: 'a', 1: 'b' }; return JSON.stringify(splice.call(o, 0, 1)); }
