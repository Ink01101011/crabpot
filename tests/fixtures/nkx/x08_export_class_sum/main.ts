import { total } from './lib.ts';
export function probe(): string {
  return JSON.stringify([total()]);
}
