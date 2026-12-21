import { format, hexLen } from './lib.ts';
export function probe(): string {
  return JSON.stringify([format(1, 'y'), hexLen([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])]);
}
