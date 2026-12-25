import { createHash } from 'node:crypto';
const t = (f: () => unknown): string => { try { return String(f()); } catch (e: any) { return "THROW " + e.name + " " + e.code + ": " + e.message; } };
export function probe(): string {
  const h = createHash('sha1');
  h.digest();
  return [t(() => h.digest()), t(() => h.update('x')), t(() => createHash('whirlpool-x')), t(() => createHash(1 as any)), t(() => createHash(undefined as any)), t(() => createHash('md5').update({} as any)), t(() => createHash('md5').update(undefined as any)), t(() => createHash('md5').update(true as any))].join(' | ');
}
