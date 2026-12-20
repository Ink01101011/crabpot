// Through a namespace object: the member reads the current value.
import * as c from "./counter.ts";

export function probe(): string {
  const before = c.count;
  c.inc();
  return JSON.stringify([before, c.count, Object.keys(c).sort()]);
}
