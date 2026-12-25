export function probe(): string {
  const a: unknown[] = [, 'x'];
  return [Object.hasOwn(a, 0), Object.hasOwn(a, 1), Array.isArray(a), typeof a].join(' | ');
}
