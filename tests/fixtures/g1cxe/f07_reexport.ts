import { deux, two } from "./barrel.ts";
function call1(f: any): any { return f(1); }
export function probe(): string { return [call1(deux), call1(two), deux === two].join("|"); }
