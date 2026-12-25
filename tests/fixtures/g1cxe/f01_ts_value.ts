import dflt, { two, opt, arrow, rest, none } from "./lib.ts";
function call1(f: any): any { return f(1); }
function call0(f: any): any { return f(); }
function call3(f: any): any { return f(1, "b", 3); }
export function probe(): string { const g: any = two; const all: any[] = [two, opt, arrow, dflt, rest, none]; return [g(1), ...all.map(f => call1(f)), ...all.map(f => call0(f)), call3(two), call3(rest), call3(none)].join("|"); }
