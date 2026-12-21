// A live binding of a module in an import cycle, read in functions only (never at module time).
import { hits, hit } from "./a.ts";

let bumps = 0;
export function bump(): number {
  bumps += 1;
  return bumps;
}

export function probe(): string {
  const before = hits;
  hit();
  hit();
  return JSON.stringify([before, hits, bumps]);
}
