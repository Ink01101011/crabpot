import * as lib from "./lib.ts";
function call1(f: any): any { return f(1); }
export function probe(): string { const l: any = lib; return [call1(lib.two), call1(l.arrow), l.two(1), call1(l["two"])].join("|"); }
