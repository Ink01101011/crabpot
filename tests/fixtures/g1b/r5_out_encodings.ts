import { createHash } from 'node:crypto';
export function probe(): string {
  const d = (e: any) => createHash('sha1').update('k').digest(e);
  const x: any = d('nope');
  const y: any = d('buffer');
  return [d('hex'), d('HEX'), d('base64'), d('base64url'), d('latin1').length, d('binary').length, typeof x, x.length, typeof y, d('ascii').length, d('utf16le').length].join(',');
}
