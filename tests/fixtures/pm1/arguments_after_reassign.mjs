function f(x) { x = 9; return arguments[0] + ':' + arguments.length; }
function h(a, b) { b = 'B'; const args = arguments; return [args[0], args[1], args.length, a, b].join(','); }
export function probe() { return [f(1), h('a', 'b'), h('z')].join('|'); }
