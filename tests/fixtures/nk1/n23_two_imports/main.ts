// Two import bindings from two modules that NFKC folds into one.
import { ﬁx } from "./a.ts";
import { fix } from "./b.ts";
export function probe(): string {
  return JSON.stringify([ﬁx, fix]);
}
