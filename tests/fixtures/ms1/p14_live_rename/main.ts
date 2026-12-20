// Through `export { x as y }`: the current value.
import { current, raise } from "./state.ts";

export function probe(): string {
  const before = current;
  raise();
  raise();
  return JSON.stringify([before, current]);
}
