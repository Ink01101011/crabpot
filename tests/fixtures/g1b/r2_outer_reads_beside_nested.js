function f() { const g = function () { return 1; }; return g() + arguments.length; }
export function probe() { return [typeof f, f(), f(1, 2), f.length].join(' | '); }
