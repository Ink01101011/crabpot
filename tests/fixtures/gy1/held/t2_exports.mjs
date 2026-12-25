import { def, h, again, cls } from './t2_exports_barrel.mjs';
import * as ns from './t2_exports_lib.mjs';
export function probe() { const a = def(1), b = h(2), c = again(3); const r = []; for (const it of [a, b, c, ns.h(4), ns.def(5), new cls().m(6)]) { for (const x of it) { r.push(x); break; } r.push([...it]); } const w = ns.h; const q = w(7); r.push([...q], [...q]); return JSON.stringify(r); }
