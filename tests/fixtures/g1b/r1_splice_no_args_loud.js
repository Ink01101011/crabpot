var splice = Array.prototype.splice;
export function probe() { var a = [1, 2]; return JSON.stringify([splice.call(a), a]); }
