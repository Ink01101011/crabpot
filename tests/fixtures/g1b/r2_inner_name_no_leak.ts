const inner = 'outer';
const g = function inner(): string { return typeof inner + ':' + arguments.length + ':' + typeof 'function'; };
export function probe(): string {
  return [g(), g(1, 2), inner, g.name].join(' | ');
}
