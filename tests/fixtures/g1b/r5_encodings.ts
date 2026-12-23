import { createHash } from 'node:crypto';
const t = (f: () => unknown): string => { try { return String(f()); } catch (e: any) { return "THROW " + e.name + " " + e.code + ": " + e.message; } };
export function probe(): string {
  return [createHash('md5').update('ff00', 'hex').digest('hex'), createHash('md5').update('ff00', 'HEX').digest('hex'), createHash('md5').update('aGk=', 'base64').digest('hex'), createHash('md5').update('hi', 'latin1').digest('hex'), createHash('md5').update('hi', 'utf16le').digest('hex'), createHash('md5').update('hi', 'nope' as any).digest('hex'), t(() => createHash('md5').update('abc', 'hex')), t(() => createHash('md5').update('abc', 'Hex'))].join(',');
}
