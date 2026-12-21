import { self, C } from './lib.ts';
import * as ns from './lib.ts';
export function probe(): string {
  return JSON.stringify([self, ns.self, new C(1).n()]);
}
