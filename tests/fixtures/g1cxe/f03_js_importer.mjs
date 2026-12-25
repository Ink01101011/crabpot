import { two, opt, arrow, rest } from "./lib.ts";
function call1(f) { return f(1); }
export function probe() { return [two(1), two(), opt(1), arrow(1), rest(1), call1(two), call1(arrow), [1].map(two).join(), two(1, "b", 3)].join("|"); }
