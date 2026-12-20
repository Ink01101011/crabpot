// Module-time side effects across modules: import order, a module imported twice runs once.
import { note, order } from "./log.ts";
import { B } from "./b.ts";
import { A } from "./a.ts";
note("main " + A + B);

export function probe(): string {
  return JSON.stringify(order);
}
