// A `node:` import named as a builtin is the import: called, it is createHash.
import { createHash as String } from 'node:crypto';
export function probe(): string {
  return String('sha256').update('a').digest('hex').slice(0, 8);
}
