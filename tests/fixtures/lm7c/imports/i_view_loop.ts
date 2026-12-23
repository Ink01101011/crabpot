import { n } from './own.ts';
function run(): any { const out: any[] = []; for (const n of ['ab', 'cde']) { out.push(n.length, n[0]); } out.push(n.length); for (const [n] of [['q'], ['rs']]) { out.push(n.length, n[0]); } out.push(n[1]); return out; }
export function probe(): string {
  return JSON.stringify(run());
}
