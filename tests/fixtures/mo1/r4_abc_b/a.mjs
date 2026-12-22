import { log, attempt } from './log.mjs';
import { bv } from './b.mjs';
export const av = "A";
log.push("a sees b=" + attempt(() => bv));
