import { add, up, len, later } from "./lib.ts";
const t = (f: any): string => { try { return String(f(1)); } catch (e: any) { return e.name + ": " + e.message; } };
const t0 = (f: any): string => { try { return String(f()); } catch (e: any) { return e.name + ": " + e.message; } };
export function probe(): string { return [t(add), t0(add), add.length, up.length].join("|"); }
