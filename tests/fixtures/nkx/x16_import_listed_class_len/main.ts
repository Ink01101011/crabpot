import { len } from './lib.ts';
function empty2(xs: number[]): string { return xs.length ? 'full' : 'empty'; }
export function probe(): string {
  return JSON.stringify([new len().v, empty2([]), empty2([1])]);
}
