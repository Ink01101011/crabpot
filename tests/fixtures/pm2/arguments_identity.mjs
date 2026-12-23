function f() { return arguments === arguments; }
function g() { const a = arguments; return a === arguments; }
export function probe() { return [f(1), g(2)].join('|'); }
