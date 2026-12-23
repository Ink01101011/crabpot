import { createHash } from 'node:crypto';
export function probe(): string {
  const names = ['MD5', 'Sha1', 'SHA-256', 'sha2-384', 'RSA-SHA512', 'sha224', 'sha1WithRSAEncryption'];
  return names.map((n) => createHash(n).update('z').digest('hex').slice(0, 12)).join(',');
}
