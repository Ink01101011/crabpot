export function probe(): string {
  const a = [[, 1], [2, ,]];
  return [JSON.stringify(a), a[0].length, a[1].length, 0 in a[0], 1 in a[1]].join(' | ');
}
