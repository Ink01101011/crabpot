export function probe(): string {
  const a = [, -0];
  return [a.length, 0 in a, 1 in a, Object.is(a[1], -0), a[0] === undefined, JSON.stringify(a), Object.keys(a).join(',')].join(' | ');
}
