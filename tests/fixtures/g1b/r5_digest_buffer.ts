import { createHash } from 'node:crypto';
export function probe(): string {
  const d = createHash('md5').update('a').digest();
  return [typeof d, d.length, d.byteOffset, d.buffer.byteLength, Buffer.isBuffer(d), d[0], d[15], d.toString('hex')].join(',');
}
