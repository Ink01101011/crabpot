import { empty } from './lib.ts';
export function probe(): string {
  return JSON.stringify([empty([]), empty([1])]);
}
