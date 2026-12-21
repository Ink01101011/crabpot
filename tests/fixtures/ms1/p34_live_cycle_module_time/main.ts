// A live binding of a module in an import cycle read at module time (Node: the cycle has run `a`
// first, so it reads 0); refused (a module-level use of an import in a cycle).
import { hits, hit } from "./a.ts";

let bumps = 0;
export function bump(): number {
  bumps += 1;
  return bumps;
}
const first = hits;

export function probe(): string {
  hit();
  return JSON.stringify([first, hits, bumps]);
}
