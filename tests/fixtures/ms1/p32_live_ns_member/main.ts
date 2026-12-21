// Through a namespace object's members (`c.count`, `c.inc()`): the current value.
import * as c from "./counter.ts";

function read(): number {
  return c.count;
}

export function probe(): string {
  const before = c.count;
  c.inc();
  c.inc();
  return JSON.stringify([before, c.count, read()]);
}
