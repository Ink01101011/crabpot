import { Box as len } from './lib.ts';
function empty(xs: number[]): string { return xs.length ? 'full' : 'empty'; }
export function probe(): string {
  return JSON.stringify([new len().v, empty([]), empty([1])]);
}
