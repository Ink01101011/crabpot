function f() { return Array.prototype.slice.call(arguments, 1); }
export function probe() { return JSON.stringify(f(1, 2, 3)); }
