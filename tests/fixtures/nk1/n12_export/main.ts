// Two exports of one module that fold into one Python name.
import { ﬁx, fix } from "./lib.ts";
export function probe(): string {
  return JSON.stringify([ﬁx, fix]);
}
