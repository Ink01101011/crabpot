function isLength(v) { return typeof v == 'number' && v > -1 && v % 1 == 0; }
function isArrayLike(v) { return v != null && isLength(v.length) && typeof v != 'function'; }
export function probe() { return [new Date(5), [1], 'ab', { length: 2 }, /x/, new Map(), null].map(isArrayLike).join(); }
