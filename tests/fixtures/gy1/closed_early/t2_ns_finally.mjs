import * as ns from './t2_ns_finally_lib.mjs';
export function probe() { const it = ns.g(4); for (const x of it) { ns.log.push(x); break; } ns.log.push([...it], [...ns.plain(2)]); const p = ns.plain(1); for (const x of p) break; ns.log.push([...p]); return JSON.stringify(ns.log); }
