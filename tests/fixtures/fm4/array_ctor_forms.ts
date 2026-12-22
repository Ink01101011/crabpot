export function probe(): string {
  const A = Array;
  return [Array(3).length, new Array(1, 2).join('|'), A(2).length, A('a').join(''), A().length, new A().length].join(',');
}
