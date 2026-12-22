const M = Map;
export function probe(): string {
  const D = Date;
  const S = Set;
  const A = Array;
  return [new M([[1, 2]]).size, new D(0).getTime(), new S([1, 1]).size, new A(1, 2).length, A(0).length, new M().constructor === Map].join(',');
}
