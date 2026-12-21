import { ｌｅｎ, count } from './lib.ts';
export function probe(): string {
  return JSON.stringify([new ｌｅｎ().v, count([1, 2])]);
}
