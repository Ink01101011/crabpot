// A re-export of a non-NFKC name beside an export that NFKC folds into it, and a renamed re-export.
import { ﬁx, fix, get2 } from "./mid.ts";
export function probe(): string {
  return JSON.stringify([ﬁx, fix, get2()]);
}
