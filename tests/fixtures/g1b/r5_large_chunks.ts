import { createHash } from 'node:crypto';
export function probe(): string {
  const h = createHash('sha256');
  let s = '';
  for (let i = 0; i < 10000; i++) s += String.fromCharCode(48 + (i % 43));
  for (let i = 0; i < 20; i++) h.update(s);
  const one = createHash('sha256').update(s.repeat(20)).digest('hex');
  return [h.digest('hex') === one, one.slice(0, 16)].join(',');
}
