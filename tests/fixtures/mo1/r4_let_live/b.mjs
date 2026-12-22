import { a } from './a.mjs';
import { log, attempt } from './log.mjs';
export let n = 0;
export function inc() { n += 1; }
log.push("b sees a=" + attempt(() => a));
