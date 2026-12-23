import { createHash } from 'node:crypto';
function md5(bytes: any) {
  if (Array.isArray(bytes)) bytes = Buffer.from(bytes);
  else if (typeof bytes === 'string') bytes = Buffer.from(bytes, 'utf8');
  return createHash('md5').update(bytes).digest();
}
export function probe(): string {
  const a = md5([1, 2, 3]);
  const b = md5('hello');
  return [Array.from(a).join('.'), b.toString('hex'), a.constructor.name].join(',');
}
