export function probe(): string {
  const a = new AggregateError([1], 'm');
  const b: any = new AggregateError([], 'n');
  b.extra = 1;
  const e: any = new Error('x');
  e.errors = [2];
  return [Object.keys(a).join('/'), Object.keys(b).join('/'), Object.keys(e).join('/'), Object.entries(a).length, 'errors' in a, Object.hasOwn(a, 'errors'), a.errors.length].join('|');
}
