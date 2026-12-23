var arrayProto = Array.prototype;
function apply(f, target, args) { return f.apply(target, args); }
export function probe() { var xs = [3, 4]; return JSON.stringify([apply(arrayProto.slice, xs, [1]), apply(arrayProto.push, xs, [5, 6]), xs]); }
