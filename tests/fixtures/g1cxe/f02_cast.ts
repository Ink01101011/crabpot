import { two, arrow } from "./lib.ts";
export function probe(): string { return [(two as any)(1), (two as any)(), (arrow as any)(1), (two as any)(1, "b", 3)].join("|"); }
