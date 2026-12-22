export function probe(): string {
  const out: any[] = [];
  const a = new AggregateError(new Set([1, 2]), 'm');
  out.push(a.errors.join('+'), a.message, a.name, String(a), a instanceof Error, a instanceof AggregateError);
  const b = new AggregateError('xy');
  out.push(JSON.stringify(b.errors), JSON.stringify(b.message), 'message' in b);
  const c = new AggregateError([]);
  out.push(String(c), Object.keys(c).join('/'));
  return out.join(',');
}
