import { two, strict } from "./lib.ts";
import { run, later, typed } from "./run.ts";
export function probe(): string { return [run(two), later(2, two), typed(strict), typed(two)].join("|"); }
