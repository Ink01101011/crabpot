import { createHash } from 'node:crypto';
export function probe(): string {
  const h = createHash('md5');
  const r = h.update('a');
  const s = h.update(Buffer.from('b'));
  return [r === h, s === h, h.digest('hex') === createHash('md5').update('ab').digest('hex'), typeof h, String(h)].join(',');
}
