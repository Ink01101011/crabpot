// Through a re-export chain (`export { x } from`, `export *`): the current value.
import { count, inc } from "./hub.ts";
import { count as viaStar } from "./star.ts";

export function probe(): string {
  const before = [count, viaStar];
  inc();
  return JSON.stringify([before, count, viaStar]);
}
