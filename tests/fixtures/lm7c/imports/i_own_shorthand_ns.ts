import * as own from './own.ts';
function go(r: any): any { return r.toString(16); }
function run(): any { return [go({ toString: own.toString }), own.toString(3)]; }
export function probe(): string {
  return JSON.stringify(run());
}
