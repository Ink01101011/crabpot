// Imports that fold into a module name of the importing module.
import { ﬁx, ｈelp } from "./lib.ts";
const fix = "main-fix";
function help(): string { return "main-help"; }
export function probe(): string {
  return JSON.stringify([ﬁx, fix, ｈelp(), help()]);
}
