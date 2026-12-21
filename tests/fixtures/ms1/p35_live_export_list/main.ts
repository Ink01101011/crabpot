// An export list of an imported live binding (`import { count }; export { count }`), read through it.
import { count } from "./hub.ts";
import { bump } from "./state.ts";

export function probe(): string {
  const before = count;
  bump();
  return JSON.stringify([before, count]);
}
