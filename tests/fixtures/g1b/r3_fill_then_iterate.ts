export function probe(): string {
  const a: number[] = [, 2, , 4] as number[];
  a[0] = 1; a[2] = 3;
  return [a.map((x) => x * 2).join(','), a.filter((x) => x > 1).length, Object.keys(a).length].join(' | ');
}
