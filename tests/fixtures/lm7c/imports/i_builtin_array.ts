import { Array } from './own.ts';
function run(): any { const A = Array; return [A.isArray([1]), Array.isArray(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}
