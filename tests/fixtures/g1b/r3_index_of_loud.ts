export function probe(): string {
  const a: unknown[] = [, 1];
  a.push(2);
  return [a.length, a.join('/'), a.indexOf(2)].join(' | ');
}
