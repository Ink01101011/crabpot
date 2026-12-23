const f = function (x: number): string {
  const g = () => arguments.length + ':' + arguments[0];
  return typeof g === 'function' ? g() : 'no';
};
export function probe(): string {
  return [f(1), f(2, 3 as never)].join(' | ');
}
