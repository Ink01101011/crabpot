import { idx, cmp } from "./lib.ts";
export function probe(): string { return [[4, 5].map(idx as any).join("/"), [3, 1, 2].sort(cmp).join()].join("|"); }
