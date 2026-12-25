import { log, gen } from './s2_import_finally_lib.mjs';
export function probe() { for (const x of gen(1)) { log.push(x); break; } log.push('after'); return JSON.stringify(log); }
