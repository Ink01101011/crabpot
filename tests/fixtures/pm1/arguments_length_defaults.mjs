function f(a, b = 2) { return arguments.length + ':' + b; }
export function probe() { return [f(), f(1), f(1, 5), f(1, 2, 3)].join('|'); }
