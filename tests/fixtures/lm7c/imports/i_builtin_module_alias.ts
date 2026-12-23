import { Object } from './own.ts';
const O = Object;
function run(): any { return [O.keys({ a: 1 }), O.is(1, 2)]; }
export function probe(): string {
  return JSON.stringify(run());
}
