import { s } from './own.ts';
function go(r: any): any { const out: any[] = [s.length, s[0]]; { const s = `${r}abc`; out.push(s.length, s[1]); } out.push(s.length, s[3]); return out; }
function run(): any { return go('x😀'); }
export function probe(): string {
  return JSON.stringify(run());
}
