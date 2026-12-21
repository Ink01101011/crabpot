import { ｓｅｌｆ, C } from './lib.ts';
export function probe(): string {
  return JSON.stringify([ｓｅｌｆ(1), new C(2).n()]);
}
