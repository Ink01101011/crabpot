import { gen, pairs as pp } from './s2_import_lib.mjs';
import * as ns from './s2_import_lib.mjs';
export function probe() { const it = gen(3); const r = [...it, '|', ...it]; for (const x of gen(1) ) r.push(x); const c = r.length ? gen(5) : []; for (const x of c) { r.push(x); break; } r.push([...c]); const n = ns.gen(8); for (const x of n) { r.push(x); break; } r.push([...n], [...pp()]); return JSON.stringify(r); }
