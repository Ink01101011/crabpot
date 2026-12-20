// An exported name and a private name of one module that NFKC folds.
import { fix, both } from "./lib.ts";
export function probe(): string {
  return JSON.stringify([fix, both()]);
}
