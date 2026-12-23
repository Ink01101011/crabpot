import { K } from './own.ts';
function go(r: any): any { return r.hit(1); }
function run(): any { const a = go(new K()); { class K { hit(x: any): any { return 'local' + x; } } return [a, go(new K())]; } }
export function probe(): string {
  return JSON.stringify(run());
}
