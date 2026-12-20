// An import read inside a function whose local folds into it.
import { ﬁx } from "./lib.ts";
export function probe(): string {
  const fix = "local";
  return JSON.stringify([ﬁx, fix]);
}
