// J105-LM8b: `Array.isArray` is true of a Proxy of an array, which another file makes.
import { proxies } from './proxy_maker.js';

export function uses(p: any): string {
  const r: any[] = [];
  const t = (f: () => any): void => { try { r.push(f()); } catch (e) { r.push((e as Error).name); } };
  t(() => { const q = p; return Array.isArray(q) ? q.length + 1 : 'no'; });
  t(() => { const q = p; if (Array.isArray(q)) { let s = ''; for (const x of q) s += x; return s; } return 'no'; });
  t(() => { const q = p; return Array.isArray(q) ? [...q].join('-') : 'no'; });
  t(() => { const q = p; if (!Array.isArray(q)) return 'no'; q[0] = 9; return q.length + ':' + q[0]; });
  t(() => { const q = p; return Array.isArray(q) && q.length > 0 ? q[0] + q.length : 'no'; });
  t(() => { const q = p; return Array.isArray(q) ? Object.keys(q).length + (q as any)[1] : 'no'; });
  t(() => (Array.isArray(p) ? 'T' : 'F'));
  return r.join('|');
}

export function probe(): string {
  return proxies().map((p: any) => uses(p)).join('\n');
}
