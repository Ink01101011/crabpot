import { Object } from './own.ts';
function run(): any { const O = Object; return [O.keys({ a: 1 }), Object.keys({ a: 1 }), Object.is(1, 2)]; }
export function probe(): string {
  return JSON.stringify(run());
}
