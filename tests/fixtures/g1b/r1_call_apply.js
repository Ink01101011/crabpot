var push = Array.prototype.push;
var slice = [].slice;
export function probe() { var xs = [1]; var n = push.call(xs, 2, 3); var m = push.apply(xs, [4]); return JSON.stringify([n, m, xs, slice.call(xs, 1, 3), slice.call(xs, -2), slice.apply(xs, [0, 1])]); }
