import { createHash } from 'node:crypto';
export function probe(): string {
  const u = new Uint8Array([0, 1, 2, 250, 255]);
  const b = Buffer.from([0, 1, 2, 250, 255]);
  const big = new Uint32Array([1, 0xffffffff]);
  const dv = new DataView(new Uint8Array([9, 8, 7, 6]).buffer, 1, 2);
  return [createHash('md5').update(u).digest('hex'), createHash('md5').update(b).digest('hex'), createHash('md5').update(big).digest('hex'), createHash('md5').update(dv).digest('hex'), createHash('md5').update(u.subarray(1, 3)).digest('hex')].join(',');
}
