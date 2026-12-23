import { createHash } from 'node:crypto';
export function probe(): string {
  return [createHash('md5').update('').digest('hex'), createHash('sha1').update('abc').digest('hex'), createHash('md5').update('The quick brown fox').digest('base64')].join(',');
}
