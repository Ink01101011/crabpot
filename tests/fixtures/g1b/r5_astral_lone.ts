import { createHash } from 'node:crypto';
export function probe(): string {
  return [createHash('sha1').update('\u{1F600}x').digest('hex'), createHash('sha1').update('a\uDC00b').digest('hex'), createHash('sha1').update('\u00e9').digest('hex')].join(',');
}
