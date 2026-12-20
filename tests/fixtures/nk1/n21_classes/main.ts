// Classes whose names NFKC folds: an exported one beside a private one, and two private ones.
import { both } from "./lib.ts";
export function probe(): string {
  return JSON.stringify([both()]);
}
