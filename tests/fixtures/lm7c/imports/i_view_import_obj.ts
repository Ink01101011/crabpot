import { n } from './own.ts';
function go(r: any): any { const out: any[] = [n.length, n[1]]; { const n = `${r}abc`; out.push(n.length, n[1]); } out.push(n.length, n[1]); return out; }
function run(): any { return go('x'); }
export function probe(): string {
  return JSON.stringify(run());
}
