import { put, hold, make } from "./lib.mjs";
const show = a => a.length + ":" + Array.from({ length: a.length }, (_, i) => (i in a ? JSON.stringify(a[i]) : "_")).join(",");
export function probe() { const a = []; put(a, 2, 1); put(hold.list, 1, "h"); const m = make(); put(m, 2, "m"); return [show(a), show(hold.list), show(m), show(make())].join("|"); }
