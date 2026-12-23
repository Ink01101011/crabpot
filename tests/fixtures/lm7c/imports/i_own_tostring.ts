import { toString, K } from './own.ts';
function go(r: any): any { return r.toString(16); }
function run(): any { return [toString(1), go(new K()), go({ toString }), go(255)]; }
export function probe(): string {
  return JSON.stringify(run());
}
