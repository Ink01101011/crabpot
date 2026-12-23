import { createHash } from 'node:crypto';
export function probe(): string {
  return createHash('sha3-256').update('a').digest('hex');
}
