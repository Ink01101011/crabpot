export function probe(): string {
  const a: unknown[] = [, , 'c'];
  a[1] = 'b';
  return [0 in a, 1 in a, Object.keys(a).join(','), a.length].join(' | ');
}
