const a = function alpha(x: number, y: number) { return typeof x === 'function' ? 0 : arguments.length; };
const b = function (x: number, y = 2) { return 'function' + arguments.length; };
export function probe(): string {
  return [a.name, a.length, b.name, b.length, a(1, 2), b(1)].join(' | ');
}
