// An imported `let` that its module's function reassigns reads the current value (a live binding).
import { count, inc } from "./counter.ts";

function read(): number {
  return count;
}

export function probe(): string {
  const before = count;
  inc();
  inc();
  return JSON.stringify([before, count, read()]);
}
