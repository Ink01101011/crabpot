// Writing an imported binding throws Node's TypeError.
import { count, inc } from "./counter.ts";

export function probe(): string {
  inc();
  let msg = "none";
  try {
    // @ts-ignore: an import is read-only
    count = 5;
  } catch (e) {
    msg = (e as Error).name + ": " + (e as Error).message;
  }
  return JSON.stringify([count, msg]);
}
